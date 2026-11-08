//! The client side of connecting: the offline handshake, then the connected handshake, then a [`Connection`]
//! (spec raknet-transport T2 to T4, "Order seen").
//!
//! Sequence: open request 1, reply 1, open request 2, reply 2, then a connection request (reliable), the server's
//! "connection accepted", and our "new incoming connection". After that game packets flow.

use std::collections::VecDeque;
use std::net::{Ipv4Addr, SocketAddrV4};

use pz_protocol::game::envelope::build_envelope;
use pz_protocol::raknet::connection::INTERNAL_ADDRESS_COUNT;
use pz_protocol::raknet::offline::{PROTOCOL_VERSION, STANDARD_MTU};
use pz_protocol::{Address, ConnectionMessage, Datagram, OfflineFields, OfflineMessage};

use crate::logic::transport::connection::{Connection, ConnectionEvent, ConnectionStats};
use crate::logic::transport::delivery::Delivery;
use crate::logic::transport::settings::Settings;
use crate::types::clock::Millis;

/// Wait for an offline reply before sending the request again. The offline messages are unreliable and the spec
/// saw no repeats (the server answered in the same millisecond), so this is our own choice.
const OFFLINE_RETRY_AFTER: Millis = 1000;
/// Offline requests sent before giving up.
const OFFLINE_MAX_SENDS: u32 = 5;
/// Time allowed for the whole connect, offline and connected steps together (our own choice).
const CONNECT_TIMEOUT: Millis = 10_000;
/// UDP header bytes added to the MTU (spec T2.1): a datagram holds at most `MTU - 28` bytes.
const UDP_AND_IP_HEADER_BYTES: usize = 28;
/// The channel of the connected handshake messages (spec T4.1 to T4.3).
const HANDSHAKE_CHANNEL: u8 = 0;
/// The security byte of the connection request, 0 in every observed login (spec T4.1).
const NO_SECURITY: u8 = 0;

/// Who we are and where we connect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientTransportConfig {
	/// The server's address.
	pub server: SocketAddrV4,
	/// A 64-bit value we choose for this connection (spec T2: any value is accepted).
	pub guid: u64,
	/// MTU announced in request 1.
	pub mtu: u16,
	/// Timers and sizes for the connected phase.
	pub settings: Settings,
}

impl ClientTransportConfig {
	/// The standard MTU and client settings.
	pub fn new(
		server: SocketAddrV4,
		guid: u64,
	) -> Self {
		Self {
			server,
			guid,
			mtu: STANDARD_MTU,
			settings: Settings::client(),
		}
	}
}

/// Why connecting failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectFailure {
	/// The server speaks another protocol version (spec T2.5); it names the one it accepts.
	IncompatibleProtocol {
		/// The version the server accepts.
		server_protocol: u8,
	},
	/// The server has no free connection (spec T4: id 0x14).
	ServerFull,
	/// An offline reply did not come after all repeats, or the connect took too long.
	NoAnswer,
}

/// What the transport tells its owner.
#[derive(Debug, Clone, PartialEq)]
pub enum TransportEvent {
	/// The connected handshake finished; game packets may be sent.
	Connected,
	/// Connecting failed.
	ConnectFailed(ConnectFailure),
	/// A game packet arrived.
	Game {
		/// Packet type id.
		type_id: u16,
		/// The body after the type id.
		body: Vec<u8>,
		/// Reliability of the frame that carried it.
		reliability: pz_protocol::Reliability,
		/// Ordering channel, for ordered frames.
		channel: Option<u8>,
	},
	/// The server sent a disconnect notification (spec T4.6).
	Disconnected,
	/// The server went silent for the timeout.
	TimedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
	AwaitOpenReply1,
	AwaitOpenReply2,
	AwaitAccepted,
	Connected,
	Failed,
}

/// The client end of a connection to a server, from the first offline datagram on.
#[derive(Debug)]
pub struct ClientTransport {
	config: ClientTransportConfig,
	step: Step,
	started: Millis,
	last_offline_send: Millis,
	offline_sends: u32,
	agreed_mtu: u16,
	offline_outbox: VecDeque<Vec<u8>>,
	connection: Connection,
	events: VecDeque<TransportEvent>,
}

impl ClientTransport {
	/// Starts connecting at `now`: request 1 is ready to be sent at once.
	pub fn new(
		config: ClientTransportConfig,
		now: Millis,
	) -> Self {
		let mut transport = Self {
			config,
			step: Step::AwaitOpenReply1,
			started: now,
			last_offline_send: now,
			offline_sends: 0,
			agreed_mtu: config.mtu,
			offline_outbox: VecDeque::new(),
			connection: Connection::new(config.settings, now),
			events: VecDeque::new(),
		};
		transport.send_offline_request(now);
		transport
	}

	/// True once game packets may be sent.
	pub fn is_connected(&self) -> bool {
		self.step == Step::Connected && !self.connection.is_closed()
	}

	/// The connected-phase counters.
	pub fn stats(&self) -> ConnectionStats {
		self.connection.stats()
	}

	/// Round trip estimate from acknowledgements, in milliseconds.
	pub fn round_trip(&self) -> Option<Millis> {
		self.connection.round_trip()
	}

	/// Queues a game packet: the 0x86 envelope is added here.
	pub fn send_game(
		&mut self,
		type_id: u16,
		body: &[u8],
		delivery: Delivery,
	) {
		if self.step == Step::Connected {
			self.connection.send(&build_envelope(type_id, body), delivery);
		}
	}

	/// Leaves the connection: tells the server and stops.
	pub fn disconnect(
		&mut self,
		now: Millis,
	) {
		if self.step == Step::Connected {
			self.connection.close(now);
		}
	}

	/// Takes one received UDP payload.
	pub fn handle_datagram(
		&mut self,
		now: Millis,
		bytes: &[u8],
	) {
		if let Ok(Datagram::Offline(message)) = Datagram::decode(bytes) {
			self.on_offline_message(now, &message);
			return;
		}
		if matches!(self.step, Step::AwaitAccepted | Step::Connected) {
			self.connection.handle_datagram(now, bytes);
			self.drain_connection_events(now);
		}
	}

	fn on_offline_message(
		&mut self,
		now: Millis,
		message: &OfflineMessage,
	) {
		let Ok(fields) = message.fields() else {
			return;
		};
		match (self.step, fields) {
			(
				Step::AwaitOpenReply1,
				OfflineFields::OpenReply1 {
					mtu,
					..
				},
			) => {
				self.agreed_mtu = mtu;
				self.send_open_request_2(now);
			}
			(
				Step::AwaitOpenReply2,
				OfflineFields::OpenReply2 {
					mtu,
					..
				},
			) => {
				self.agreed_mtu = mtu;
				self.connection.set_max_datagram_bytes(
					usize::from(mtu).saturating_sub(UDP_AND_IP_HEADER_BYTES),
				);
				self.send_connection_request(now);
			}
			(
				Step::AwaitOpenReply1 | Step::AwaitOpenReply2,
				OfflineFields::IncompatibleProtocol {
					protocol,
					..
				},
			) => {
				self.fail(ConnectFailure::IncompatibleProtocol {
					server_protocol: protocol,
				});
			}
			_ => {}
		}
	}

	fn send_offline_request(
		&mut self,
		now: Millis,
	) {
		let fields = match self.step {
			Step::AwaitOpenReply1 => OfflineFields::OpenRequest1 {
				protocol: PROTOCOL_VERSION,
				mtu: self.config.mtu,
			},
			_ => OfflineFields::OpenRequest2 {
				server_address: address_of(self.config.server),
				mtu: self.agreed_mtu,
				client_guid: self.config.guid,
			},
		};
		self.last_offline_send = now;
		self.offline_sends += 1;
		let datagram = fields.to_message().map(Datagram::Offline).and_then(|d| d.encode());
		if let Ok(bytes) = datagram {
			self.offline_outbox.push_back(bytes);
		}
	}

	fn send_open_request_2(
		&mut self,
		now: Millis,
	) {
		self.step = Step::AwaitOpenReply2;
		self.offline_sends = 0;
		self.send_offline_request(now);
	}

	fn send_connection_request(
		&mut self,
		now: Millis,
	) {
		self.step = Step::AwaitAccepted;
		let request = ConnectionMessage::Request {
			guid: self.config.guid,
			time: now,
			security: NO_SECURITY,
		};
		self.connection.send_connection_message(&request, Delivery::Reliable);
	}

	fn drain_connection_events(
		&mut self,
		now: Millis,
	) {
		while let Some(event) = self.connection.pop_event() {
			match event {
				ConnectionEvent::Handshake(ConnectionMessage::Accepted {
					server_time,
					..
				}) => {
					self.on_accepted(now, server_time);
				}
				ConnectionEvent::Handshake(ConnectionMessage::NoFreeConnections) => {
					self.fail(ConnectFailure::ServerFull);
				}
				ConnectionEvent::Handshake(_) => {}
				ConnectionEvent::Game {
					type_id,
					body,
					reliability,
					channel,
				} => self.events.push_back(TransportEvent::Game {
					type_id,
					body,
					reliability,
					channel,
				}),
				ConnectionEvent::Disconnected => {
					self.events.push_back(TransportEvent::Disconnected)
				}
				ConnectionEvent::TimedOut => self.events.push_back(TransportEvent::TimedOut),
			}
		}
	}

	fn on_accepted(
		&mut self,
		now: Millis,
		server_time: u64,
	) {
		if self.step != Step::AwaitAccepted {
			return;
		}
		let message = ConnectionMessage::NewIncomingConnection {
			server_address: address_of(self.config.server),
			internal_addresses: [Address {
				ip: Ipv4Addr::LOCALHOST,
				port: 0,
			}; INTERNAL_ADDRESS_COUNT],
			server_time,
			client_time: now,
		};
		self.connection.send_connection_message(
			&message,
			Delivery::ReliableOrdered {
				channel: HANDSHAKE_CHANNEL,
			},
		);
		self.step = Step::Connected;
		self.connection.start_keepalive(now);
		self.events.push_back(TransportEvent::Connected);
	}

	fn fail(
		&mut self,
		failure: ConnectFailure,
	) {
		if self.step != Step::Failed {
			self.step = Step::Failed;
			self.events.push_back(TransportEvent::ConnectFailed(failure));
		}
	}

	/// Runs the timers: offline repeats, the connect timeout and everything in the connection.
	pub fn update(
		&mut self,
		now: Millis,
	) {
		self.retry_or_give_up(now);
		if matches!(self.step, Step::AwaitAccepted | Step::Connected) {
			self.connection.update(now);
			self.drain_connection_events(now);
		}
	}

	fn retry_or_give_up(
		&mut self,
		now: Millis,
	) {
		let waiting = matches!(
			self.step,
			Step::AwaitOpenReply1 | Step::AwaitOpenReply2 | Step::AwaitAccepted
		);
		if waiting && now.saturating_sub(self.started) >= CONNECT_TIMEOUT {
			self.fail(ConnectFailure::NoAnswer);
			return;
		}
		let offline = matches!(self.step, Step::AwaitOpenReply1 | Step::AwaitOpenReply2);
		if !offline || now.saturating_sub(self.last_offline_send) < OFFLINE_RETRY_AFTER {
			return;
		}
		if self.offline_sends >= OFFLINE_MAX_SENDS {
			self.fail(ConnectFailure::NoAnswer);
			return;
		}
		self.send_offline_request(now);
	}

	/// The next datagram to put on the wire.
	pub fn pop_datagram(&mut self) -> Option<Vec<u8>> {
		self.offline_outbox.pop_front().or_else(|| self.connection.pop_datagram())
	}

	/// The next event for the owner.
	pub fn pop_event(&mut self) -> Option<TransportEvent> {
		self.events.pop_front()
	}

	/// The earliest time [`ClientTransport::update`] has work to do.
	pub fn next_wake(&self) -> Option<Millis> {
		let offline_retry = matches!(self.step, Step::AwaitOpenReply1 | Step::AwaitOpenReply2)
			.then_some(self.last_offline_send + OFFLINE_RETRY_AFTER);
		let connect_deadline = (self.step != Step::Connected && self.step != Step::Failed)
			.then_some(self.started + CONNECT_TIMEOUT);
		[offline_retry, connect_deadline, self.connection.next_wake()].into_iter().flatten().min()
	}

	/// True when something is queued and a call to [`ClientTransport::update`] would send it.
	pub fn has_pending_output(&self) -> bool {
		!self.offline_outbox.is_empty() || self.connection.has_pending_output()
	}
}

fn address_of(address: SocketAddrV4) -> Address {
	Address {
		ip: *address.ip(),
		port: address.port(),
	}
}
