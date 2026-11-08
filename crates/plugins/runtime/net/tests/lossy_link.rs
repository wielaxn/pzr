//! The transport under loss, duplication and reordering, with two `Connection`s wired to each other (no sockets, no
//! clock): reliable messages arrive once and in order, resends follow the settings, silence ends the connection
//! (spec raknet-transport T6 to T9, checksum-and-loss L1 to L4).

mod common;

use common::link::{Pipe, clean, rough};
use pz_net::Millis;
use pz_net::transport::connection::ConnectionEvent;
use pz_net::transport::{Connection, Delivery, Settings};
use pz_protocol::game::envelope::build_envelope;
use pz_protocol::{AckDatagram, AckRecord, ConnectionMessage, Datagram};

struct Pair {
	a: Connection,
	b: Connection,
	a_to_b: Pipe,
	b_to_a: Pipe,
	now: Millis,
	received_by_b: Vec<(u16, Vec<u8>, Option<u8>)>,
	other_events_of_b: Vec<ConnectionEvent>,
}

impl Pair {
	fn new(
		rule: fn(u64) -> Vec<Millis>,
		settings: Settings,
	) -> Self {
		Self {
			a: Connection::new(settings, 0),
			b: Connection::new(settings, 0),
			a_to_b: Pipe::new(rule),
			b_to_a: Pipe::new(rule),
			now: 0,
			received_by_b: Vec::new(),
			other_events_of_b: Vec::new(),
		}
	}

	fn run(
		&mut self,
		milliseconds: Millis,
	) {
		for _ in 0..milliseconds {
			self.now += 1;
			for datagram in self.a_to_b.take_due(self.now) {
				self.b.handle_datagram(self.now, &datagram);
			}
			for datagram in self.b_to_a.take_due(self.now) {
				self.a.handle_datagram(self.now, &datagram);
			}
			self.a.update(self.now);
			self.b.update(self.now);
			while let Some(datagram) = self.a.pop_datagram() {
				self.a_to_b.put(self.now, datagram);
			}
			while let Some(datagram) = self.b.pop_datagram() {
				self.b_to_a.put(self.now, datagram);
			}
			while let Some(event) = self.b.pop_event() {
				match event {
					ConnectionEvent::Game {
						type_id,
						body,
						channel,
						..
					} => self.received_by_b.push((type_id, body, channel)),
					other => self.other_events_of_b.push(other),
				}
			}
		}
	}

	fn send_game(
		&mut self,
		type_id: u16,
		body: &[u8],
		delivery: Delivery,
	) {
		self.a.send(&build_envelope(type_id, body), delivery);
	}
}

/// Settings for the lossy tests: the server's quick resend, and no limit on tries (the stock server never gives up).
const LOSSY: Settings = Settings {
	resend_after: 40,
	max_sends: u32::MAX,
	..Settings::client()
};

fn big_body(
	size: usize,
	seed: u8,
) -> Vec<u8> {
	(0..size).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect()
}

#[test]
fn reliable_messages_arrive_once_and_in_order_over_a_lossy_link() {
	let mut pair = Pair::new(rough, LOSSY);
	let mut expected: Vec<(u16, Vec<u8>)> = Vec::new();
	for i in 0..60u16 {
		let size = [10, 300, 1400, 1432, 1433, 5000, 17_000][usize::from(i) % 7];
		let body = big_body(size, i as u8);
		pair.send_game(
			100 + i,
			&body,
			Delivery::ReliableOrdered {
				channel: 0,
			},
		);
		expected.push((100 + i, body));
		pair.run(3);
	}
	pair.run(3000);
	let got: Vec<(u16, Vec<u8>)> =
		pair.received_by_b.iter().map(|(t, b, _)| (*t, b.clone())).collect();
	assert_eq!(got.len(), expected.len(), "every message exactly once");
	assert_eq!(got, expected, "in order");
	let stats = pair.a.stats();
	assert!(stats.send.resends > 0, "the lost datagrams were sent again");
	assert_eq!(stats.send.given_up, 0);
	assert!(pair.b.stats().receive.duplicate_frames > 0, "duplicates were dropped");
}

#[test]
fn ordering_channels_are_independent() {
	let mut pair = Pair::new(rough, LOSSY);
	for i in 0..20u16 {
		pair.send_game(
			i,
			&[i as u8],
			Delivery::ReliableOrdered {
				channel: 1 + (i % 2) as u8,
			},
		);
		pair.run(2);
	}
	pair.run(2000);
	for channel in [1u8, 2] {
		let ids: Vec<u16> = pair
			.received_by_b
			.iter()
			.filter(|(_, _, c)| *c == Some(channel))
			.map(|(t, _, _)| *t)
			.collect();
		let mut sorted = ids.clone();
		sorted.sort_unstable();
		assert_eq!(ids, sorted, "channel {channel} delivers in order");
		assert_eq!(ids.len(), 10);
	}
}

#[test]
fn an_unacknowledged_datagram_is_sent_again_after_the_wait_with_a_new_number_and_the_same_index() {
	let settings = Settings::client();
	let mut sender = Connection::new(settings, 0);
	sender.send(&build_envelope(7, b"hello"), Delivery::Reliable);
	sender.update(0);
	let first = sender.pop_datagram().unwrap();
	sender.update(settings.resend_after - 1);
	assert!(sender.pop_datagram().is_none(), "not yet");
	sender.update(settings.resend_after);
	let second = sender.pop_datagram().expect("sent again after the wait");
	let (Datagram::Data(a), Datagram::Data(b)) =
		(Datagram::decode(&first).unwrap(), Datagram::decode(&second).unwrap())
	else {
		panic!("data datagrams");
	};
	assert_eq!((a.number, b.number), (0, 1));
	assert_eq!(a.frames[0].reliable_index, b.frames[0].reliable_index);
	assert_eq!(a.frames[0].payload, b.frames[0].payload);
}

#[test]
fn a_datagram_is_given_up_after_the_last_allowed_send() {
	let settings = Settings {
		max_sends: 3,
		resend_after: 100,
		..Settings::client()
	};
	let mut sender = Connection::new(settings, 0);
	sender.send(&build_envelope(7, b"x"), Delivery::Reliable);
	let mut sends = 0;
	for t in (0..2000).step_by(10) {
		sender.update(t);
		while sender.pop_datagram().is_some() {
			sends += 1;
		}
	}
	assert_eq!(sends, 3);
	assert_eq!(sender.stats().send.given_up, 1);
}

#[test]
fn a_negative_acknowledgement_makes_the_sender_repeat_at_once() {
	let settings = Settings::client();
	let mut sender = Connection::new(settings, 0);
	sender.send(&build_envelope(7, b"x"), Delivery::Reliable);
	sender.update(0);
	sender.pop_datagram().unwrap();
	let nak = Datagram::Ack(AckDatagram::negative(vec![AckRecord::Single(0)])).encode().unwrap();
	sender.handle_datagram(5, &nak);
	assert!(
		sender.pop_datagram().is_some(),
		"the datagram came again without waiting for the timer"
	);
}

#[test]
fn an_acknowledgement_stops_the_resends() {
	let settings = Settings::client();
	let mut sender = Connection::new(settings, 0);
	sender.send(&build_envelope(7, b"x"), Delivery::Reliable);
	sender.update(0);
	sender.pop_datagram().unwrap();
	let ack =
		Datagram::Ack(AckDatagram::acknowledgement(vec![AckRecord::Range(0, 0)])).encode().unwrap();
	sender.handle_datagram(12, &ack);
	sender.update(10_000);
	assert!(sender.pop_datagram().is_none());
	assert_eq!(sender.round_trip(), Some(12));
}

#[test]
fn an_unreliable_message_too_big_for_one_datagram_travels_as_reliable_pieces() {
	let mut pair = Pair::new(rough, LOSSY);
	let body = big_body(6000, 3);
	pair.send_game(62, &body, Delivery::Unreliable);
	pair.run(2000);
	assert_eq!(pair.received_by_b.len(), 1);
	assert_eq!(pair.received_by_b[0].1, body);
}

#[test]
fn small_messages_queued_together_share_a_datagram() {
	let mut sender = Connection::new(Settings::client(), 0);
	for i in 0..5 {
		sender.send(&build_envelope(13, &[i; 40]), Delivery::Reliable);
	}
	sender.update(0);
	assert!(sender.pop_datagram().is_some());
	assert!(sender.pop_datagram().is_none(), "five 47-byte frames fit one datagram");
}

#[test]
fn every_datagram_stays_inside_the_mtu() {
	let mut sender = Connection::new(Settings::client(), 0);
	for i in 0..40u8 {
		sender.send(
			&build_envelope(13, &big_body(700 + usize::from(i) * 17, i)),
			Delivery::ReliableOrdered {
				channel: 5,
			},
		);
	}
	sender.send(&build_envelope(13, &big_body(30_000, 1)), Delivery::Reliable);
	sender.update(0);
	while let Some(datagram) = sender.pop_datagram() {
		assert!(datagram.len() <= 1464, "{} bytes", datagram.len());
	}
}

#[test]
fn a_silent_peer_times_the_connection_out_and_any_datagram_resets_the_clock() {
	let settings = Settings::client();
	let mut connection = Connection::new(settings, 0);
	connection.update(settings.silence_timeout - 1);
	assert!(connection.pop_event().is_none());
	let ping = Datagram::Data(pz_protocol::DataDatagram::new(
		0,
		vec![pz_protocol::Frame::unreliable(
			ConnectionMessage::Ping {
				time: 1,
			}
			.encode()
			.unwrap(),
		)],
	))
	.encode()
	.unwrap();
	connection.handle_datagram(settings.silence_timeout - 1, &ping);
	connection.update(settings.silence_timeout + 5000);
	assert!(connection.pop_event().is_none(), "the ping reset the silence clock");
	connection.update(2 * settings.silence_timeout);
	assert_eq!(connection.pop_event(), Some(ConnectionEvent::TimedOut));
	assert!(connection.is_closed());
}

#[test]
fn the_peers_disconnect_notification_closes_the_connection() {
	let mut pair = Pair::new(clean, Settings::client());
	pair.a.close(0);
	pair.run(50);
	assert!(pair.b.is_closed());
	assert_eq!(pair.other_events_of_b, vec![ConnectionEvent::Disconnected]);
}

#[test]
fn a_ping_is_answered_with_a_pong_that_echoes_its_time() {
	let mut connection = Connection::new(Settings::client(), 0);
	let ping = Datagram::Data(pz_protocol::DataDatagram::new(
		0,
		vec![pz_protocol::Frame::unreliable(
			ConnectionMessage::Ping {
				time: 4242,
			}
			.encode()
			.unwrap(),
		)],
	))
	.encode()
	.unwrap();
	connection.handle_datagram(100, &ping);
	connection.update(100);
	let mut answers = Vec::new();
	while let Some(datagram) = connection.pop_datagram() {
		if let Ok(Datagram::Data(data)) = Datagram::decode(&datagram) {
			answers.extend(
				data.frames.iter().filter_map(|f| ConnectionMessage::decode(&f.payload).ok()),
			);
		}
	}
	assert_eq!(
		answers,
		vec![ConnectionMessage::Pong {
			ping_time: 4242,
			pong_time: 100
		}]
	);
}
