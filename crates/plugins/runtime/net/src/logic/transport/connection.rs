//! One connected peer: reliability, ordering, splitting, acknowledgements, resends, pings and the silence timeout.
//! It does not know whether it is the client or the server, and it reads no clock: the caller passes `now` to every
//! call and moves datagrams in and out (spec raknet-transport T4 to T9, checksum-and-loss).

use std::collections::VecDeque;

use pz_protocol::game::envelope::{GAME_PACKET_MARKER, split_envelope};
use pz_protocol::{ConnectionMessage, Datagram, Reliability};

use crate::logic::transport::delivery::Delivery;
use crate::logic::transport::incoming::{Delivered, ReceiveSide, ReceiveStats};
use crate::logic::transport::outgoing::{SendSide, SendStats};
use crate::logic::transport::settings::Settings;
use crate::types::clock::Millis;

/// Channel of the connection-level messages the transport sends itself (spec T4.2, T4.3, T4.6).
const CONNECTION_MESSAGE_CHANNEL: u8 = 0;

/// Something the connection tells its owner.
#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionEvent {
	/// A game packet arrived (the 0x86 envelope is already split off).
	Game {
		/// Packet type id.
		type_id: u16,
		/// The body after the type id.
		body: Vec<u8>,
		/// Reliability of the frame that carried it.
		reliability: Reliability,
		/// Ordering channel, for ordered frames.
		channel: Option<u8>,
	},
	/// A connection-level message the owner has to act on: a handshake step or "no free connections".
	Handshake(ConnectionMessage),
	/// The peer sent a disconnect notification (spec T4.6).
	Disconnected,
	/// Nothing was heard from the peer for the silence timeout.
	TimedOut,
}

/// Counters from both directions plus the transport's own bookkeeping.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionStats {
	/// Sender counters.
	pub send: SendStats,
	/// Receiver counters.
	pub receive: ReceiveStats,
	/// UDP payloads received, of any kind.
	pub datagrams_in: u64,
	/// UDP payloads sent, of any kind.
	pub datagrams_out: u64,
	/// Payload bytes received.
	pub bytes_in: u64,
	/// Payload bytes sent.
	pub bytes_out: u64,
	/// Datagrams that could not be decoded.
	pub bad_datagrams: u64,
	/// Connection-level messages that could not be decoded, and game packets shorter than the envelope.
	pub bad_messages: u64,
	/// Connected pings sent.
	pub pings_sent: u64,
}

/// The connected state of one peer.
#[derive(Debug)]
pub struct Connection {
	settings: Settings,
	send: SendSide,
	receive: ReceiveSide,
	outbox: VecDeque<Vec<u8>>,
	events: VecDeque<ConnectionEvent>,
	last_heard: Millis,
	next_ping: Option<Millis>,
	closed: bool,
	counters: ConnectionStats,
}

impl Connection {
	/// A connection that starts counting silence at `now`. Pings start with [`Connection::start_keepalive`].
	pub fn new(
		settings: Settings,
		now: Millis,
	) -> Self {
		Self {
			settings,
			send: SendSide::new(settings),
			receive: ReceiveSide::new(),
			outbox: VecDeque::new(),
			events: VecDeque::new(),
			last_heard: now,
			next_ping: None,
			closed: false,
			counters: ConnectionStats::default(),
		}
	}

	/// Counters, with the sender and receiver parts filled in.
	pub fn stats(&self) -> ConnectionStats {
		ConnectionStats {
			send: self.send.stats(),
			receive: self.receive.stats(),
			..self.counters
		}
	}

	/// Round trip of the last datagram acknowledged after one send, in milliseconds.
	pub fn round_trip(&self) -> Option<Millis> {
		self.send.round_trip()
	}

	/// True after a disconnect, a timeout or [`Connection::close`].
	pub fn is_closed(&self) -> bool {
		self.closed
	}

	/// Changes the largest datagram we send, when the handshake agreed on another MTU.
	pub fn set_max_datagram_bytes(
		&mut self,
		bytes: usize,
	) {
		self.settings.max_datagram_bytes = bytes;
		self.send.set_max_datagram_bytes(bytes);
	}

	/// Starts the pings: one now, a second 11 ms later, then every 5 s (spec raknet-transport, "Keep-alive").
	pub fn start_keepalive(
		&mut self,
		now: Millis,
	) {
		self.next_ping = Some(now);
	}

	/// Queues one message for sending. It leaves with the next [`Connection::update`].
	pub fn send(
		&mut self,
		payload: &[u8],
		delivery: Delivery,
	) {
		if !self.closed {
			self.send.queue_message(payload, delivery);
		}
	}

	/// Queues a connection-level message (reliable ordered on channel 0, or unreliable for pings).
	pub fn send_connection_message(
		&mut self,
		message: &ConnectionMessage,
		delivery: Delivery,
	) {
		match message.encode() {
			Ok(bytes) => self.send(&bytes, delivery),
			Err(_) => self.counters.bad_messages += 1,
		}
	}

	/// Tells the peer we are leaving and stops accepting messages (spec T4.6).
	pub fn close(
		&mut self,
		now: Millis,
	) {
		self.send_connection_message(
			&ConnectionMessage::DisconnectNotification,
			Delivery::ReliableOrdered {
				channel: CONNECTION_MESSAGE_CHANNEL,
			},
		);
		self.update(now);
		self.closed = true;
	}

	/// Takes one received UDP payload that is not an offline message.
	pub fn handle_datagram(
		&mut self,
		now: Millis,
		bytes: &[u8],
	) {
		self.counters.datagrams_in += 1;
		self.counters.bytes_in += bytes.len() as u64;
		self.last_heard = now;
		match Datagram::decode(bytes) {
			Ok(Datagram::Data(data)) => {
				for message in self.receive.on_data(now, &data, &self.settings) {
					self.on_message(now, message);
				}
			}
			Ok(Datagram::Ack(ack)) => {
				let resends = self.send.on_ack(now, &ack);
				self.outbox.extend(resends);
			}
			Ok(Datagram::Offline(_)) | Err(_) => self.counters.bad_datagrams += 1,
		}
	}

	fn on_message(
		&mut self,
		now: Millis,
		message: Delivered,
	) {
		if message.payload.first() == Some(&GAME_PACKET_MARKER) {
			self.on_game_packet(message);
			return;
		}
		match ConnectionMessage::decode(&message.payload) {
			Ok(ConnectionMessage::Ping {
				time,
			}) => self.answer_ping(now, time),
			Ok(ConnectionMessage::Pong {
				..
			}) => {}
			Ok(ConnectionMessage::DisconnectNotification) => {
				self.closed = true;
				self.events.push_back(ConnectionEvent::Disconnected);
			}
			Ok(other) => self.events.push_back(ConnectionEvent::Handshake(other)),
			Err(_) => self.counters.bad_messages += 1,
		}
	}

	fn on_game_packet(
		&mut self,
		message: Delivered,
	) {
		match split_envelope(&message.payload) {
			Ok(envelope) => self.events.push_back(ConnectionEvent::Game {
				type_id: envelope.type_id,
				body: envelope.body.to_vec(),
				reliability: message.reliability,
				channel: message.channel,
			}),
			Err(_) => self.counters.bad_messages += 1,
		}
	}

	fn answer_ping(
		&mut self,
		now: Millis,
		ping_time: u64,
	) {
		let pong = ConnectionMessage::Pong {
			ping_time,
			pong_time: now,
		};
		self.send_connection_message(&pong, Delivery::Unreliable);
	}

	/// Runs the timers: silence timeout, pings, due acknowledgements, resends, and packs queued messages.
	pub fn update(
		&mut self,
		now: Millis,
	) {
		if self.closed {
			self.flush(now);
			return;
		}
		if now.saturating_sub(self.last_heard) >= self.settings.silence_timeout {
			self.closed = true;
			self.events.push_back(ConnectionEvent::TimedOut);
			return;
		}
		self.send_due_ping(now);
		self.flush(now);
	}

	fn send_due_ping(
		&mut self,
		now: Millis,
	) {
		let Some(due) = self.next_ping else {
			return;
		};
		if now < due {
			return;
		}
		self.counters.pings_sent += 1;
		let delay = if self.counters.pings_sent == 1 {
			self.settings.second_ping_after
		} else {
			self.settings.ping_every
		};
		self.next_ping = Some(due + delay);
		self.send_connection_message(
			&ConnectionMessage::Ping {
				time: now,
			},
			Delivery::Unreliable,
		);
	}

	fn flush(
		&mut self,
		now: Millis,
	) {
		self.outbox.extend(self.receive.due_acknowledgements(now));
		self.outbox.extend(self.send.poll(now));
	}

	/// The next datagram to put on the wire.
	pub fn pop_datagram(&mut self) -> Option<Vec<u8>> {
		let datagram = self.outbox.pop_front()?;
		self.counters.datagrams_out += 1;
		self.counters.bytes_out += datagram.len() as u64;
		Some(datagram)
	}

	/// The next event for the owner.
	pub fn pop_event(&mut self) -> Option<ConnectionEvent> {
		self.events.pop_front()
	}

	/// The earliest time [`Connection::update`] has work to do, or `None` when it only waits for the network.
	/// `Some(now)`-like values in the past mean "call update now".
	pub fn next_wake(&self) -> Option<Millis> {
		if self.closed {
			return None;
		}
		let timers = [
			self.receive.next_acknowledgement_due(),
			self.send.next_resend_due(),
			self.next_ping,
			Some(self.last_heard + self.settings.silence_timeout),
		];
		timers.into_iter().flatten().min()
	}

	/// True when messages are queued and the next [`Connection::update`] will send something.
	pub fn has_pending_output(&self) -> bool {
		self.send.has_queued_frames() || !self.outbox.is_empty()
	}
}
