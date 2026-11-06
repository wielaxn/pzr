//! Replays the server's datagrams of the stock client's session (cap12) into the transport and checks the transport
//! layer against the recording: the handshake bytes, the connected handshake, acknowledgements, pings and pongs, and
//! that every packet the server sent is handed up exactly once (spec raknet-transport T2 to T9).

mod common;

use std::collections::BTreeMap;

use common::{Replay, StreamDecoder, config_from, decode_rows, load_connection, request_2_fields};
use pz_net::SessionEvent;
use pz_protocol::{ConnectionMessage, Datagram, Direction};
use serde_json::Value;

const CAPTURE: &str = "cap12";
/// Pings the stock client sent in 103.8 s: two at the start and about one every 5 s (spec T4 "Keep-alive": 25). Ours
/// follows the rule in the spec, so it may differ by a few from the one recording.
const PING_TOLERANCE: i64 = 4;

fn replay() -> Option<(Vec<common::Row>, Replay)> {
	let rows = load_connection(CAPTURE, 0)?;
	let mut replay = Replay::new(config_from(&rows, false));
	replay.play(&rows);
	let end = rows.last()?.time;
	replay.advance_to(end + 20);
	Some((rows, replay))
}

fn first_datagrams(rows: &[common::Row], direction: Direction) -> Vec<&[u8]> {
	rows.iter()
		.filter(|r| r.direction == direction)
		.map(|r| r.bytes.as_slice())
		.collect()
}

fn connection_messages(decoder: &StreamDecoder) -> Vec<(u64, ConnectionMessage)> {
	decoder
		.messages
		.iter()
		.filter(|m| !m.is_game())
		.filter_map(|m| {
			ConnectionMessage::decode(&m.payload)
				.ok()
				.map(|c| (m.time, c))
		})
		.collect()
}

#[test]
fn the_offline_requests_equal_the_recorded_ones_byte_for_byte() {
	let Some((rows, replay)) = replay() else {
		eprintln!("skipped: capture {CAPTURE} is not on this machine");
		return;
	};
	let recorded = first_datagrams(&rows, Direction::ClientToServer);
	let ours: Vec<&[u8]> = replay
		.sent_datagrams
		.iter()
		.map(|(_, d)| d.as_slice())
		.collect();
	assert_eq!(
		ours[0], recorded[0],
		"open request 1: protocol 6, zero padded to MTU 1,492 - 28 bytes"
	);
	assert_eq!(
		ours[1], recorded[1],
		"open request 2: the server address, MTU and our GUID"
	);
}

#[test]
fn the_connected_handshake_matches_the_recording_apart_from_clock_readings_and_local_addresses() {
	let Some((rows, replay)) = replay() else {
		return;
	};
	let recorded = connection_messages(&decode_rows(&rows, Direction::ClientToServer));
	let ours = connection_messages(&replay.sent);
	let (server, guid) = request_2_fields(&rows);
	let handshake = |list: &[(u64, ConnectionMessage)]| -> Vec<ConnectionMessage> {
		list.iter()
			.map(|(_, m)| m.clone())
			.filter(|m| {
				!matches!(
					m,
					ConnectionMessage::Ping { .. } | ConnectionMessage::Pong { .. }
				)
			})
			.collect()
	};
	let (recorded, ours) = (handshake(&recorded), handshake(&ours));
	assert_eq!(
		recorded.len(),
		2,
		"connection request and new incoming connection"
	);
	let (
		ConnectionMessage::Request {
			guid: g1,
			security: s1,
			..
		},
		ConnectionMessage::Request {
			guid: g2,
			security: s2,
			..
		},
	) = (&recorded[0], &ours[0])
	else {
		panic!("the first message is the connection request");
	};
	assert_eq!((g1, s1), (g2, s2));
	assert_eq!(*g2, guid);
	let (
		ConnectionMessage::NewIncomingConnection {
			server_address: a1,
			internal_addresses: i1,
			..
		},
		ConnectionMessage::NewIncomingConnection {
			server_address: a2,
			internal_addresses: i2,
			..
		},
	) = (&recorded[1], &ours[1])
	else {
		panic!("the second message is the new incoming connection");
	};
	assert_eq!(a1, a2);
	assert_eq!((a2.ip, a2.port), (*server.ip(), server.port()));
	assert_eq!(i1.len(), i2.len(), "ten internal addresses");
	// Delivery of the two: reliable, then reliable ordered on channel 0 (spec T4.1, T4.3).
	let kinds: Vec<_> = replay
		.sent
		.messages
		.iter()
		.filter(|m| !m.is_game())
		.take(2)
		.map(|m| (m.reliability as u8, m.channel))
		.collect();
	assert_eq!(kinds, vec![(2, None), (3, Some(0))]);
}

#[test]
fn every_server_datagram_is_acknowledged_inside_the_ten_millisecond_window() {
	let Some((rows, replay)) = replay() else {
		return;
	};
	let server = decode_rows(&rows, Direction::ServerToClient);
	let acknowledged: BTreeMap<u32, u64> = replay
		.sent
		.acknowledged
		.iter()
		.flat_map(|(t, numbers)| numbers.iter().map(move |n| (*n, *t)))
		.collect();
	let mut worst = 0;
	for &(received, number) in &server.data_numbers {
		let sent = acknowledged
			.get(&number)
			.unwrap_or_else(|| panic!("datagram {number} was never acknowledged"));
		worst = worst.max(sent - received);
	}
	assert!(
		worst <= 11,
		"the slowest acknowledgement took {worst} ms; spec T9.5 measured 10.2 ms median, 20.2 max"
	);
	let count = server.data_numbers.len();
	let ack_datagrams = replay.sent.acknowledged.len();
	assert!(
		ack_datagrams < count,
		"acknowledgements share datagrams: {ack_datagrams} for {count}"
	);
}

#[test]
fn the_pings_follow_the_spec_and_every_server_ping_gets_a_pong() {
	let Some((rows, replay)) = replay() else {
		return;
	};
	let recorded_server = connection_messages(&decode_rows(&rows, Direction::ServerToClient));
	let server_pings = recorded_server
		.iter()
		.filter(|(_, m)| matches!(m, ConnectionMessage::Ping { .. }))
		.count();
	let ours = connection_messages(&replay.sent);
	let pongs = ours
		.iter()
		.filter(|(_, m)| matches!(m, ConnectionMessage::Pong { .. }))
		.count();
	let pings: Vec<u64> = ours
		.iter()
		.filter(|(_, m)| matches!(m, ConnectionMessage::Ping { .. }))
		.map(|(t, _)| *t)
		.collect();
	assert_eq!(pongs, server_pings);
	let recorded_pings = 25i64;
	assert!(
		(pings.len() as i64 - recorded_pings).abs() <= PING_TOLERANCE,
		"{} pings",
		pings.len()
	);
	assert_eq!(
		pings[1] - pings[0],
		11,
		"the second ping follows the first by 11 ms (spec T4)"
	);
	assert!(
		pings[2] - pings[1] >= 4990 && pings[2] - pings[1] <= 5010,
		"then every 5 s"
	);
}

#[test]
fn every_packet_the_server_sent_is_delivered_once_as_often_as_the_python_reference_counts_them() {
	let Some((_, replay)) = replay() else { return };
	let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../.local/golden/protocol_codec/cap12.python.json");
	let Ok(text) = std::fs::read_to_string(path) else {
		eprintln!("skipped: the Python reference report of cap12 is not on this machine");
		return;
	};
	let report: Value = serde_json::from_str(&text).unwrap();
	let mut expected = BTreeMap::new();
	for (key, entry) in report["coverage"].as_object().unwrap() {
		if let Some(id) = key.strip_prefix("s2c:") {
			expected.insert(
				id.parse::<u16>().unwrap(),
				entry["packets"].as_u64().unwrap(),
			);
		}
	}
	assert_eq!(replay.session.packet_counts().by_type, expected);
	let packets = replay
		.events
		.iter()
		.filter(|(_, e)| matches!(e, SessionEvent::Packet(_)))
		.count() as u64;
	assert_eq!(packets, expected.values().sum::<u64>());
	assert_eq!(replay.session.packet_counts().failed, 0, "no decode errors");
}

#[test]
fn the_server_datagram_numbers_have_no_gaps_so_nothing_is_asked_for_again() {
	let Some((rows, replay)) = replay() else {
		return;
	};
	let stats = replay.session.transport_stats();
	assert_eq!(stats.receive.duplicate_frames, 0);
	assert_eq!(stats.receive.bad_frames, 0);
	assert_eq!(stats.bad_datagrams, 0);
	assert_eq!(
		stats.send.resends, 0,
		"every datagram of ours was acknowledged in time"
	);
	let count = first_datagrams(&rows, Direction::ServerToClient)
		.iter()
		.filter(|d| matches!(Datagram::decode(d), Ok(Datagram::Data(_))))
		.count() as u64;
	assert_eq!(stats.receive.datagrams, count);
}
