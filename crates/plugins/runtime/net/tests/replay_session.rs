//! Replays the server side of recorded sessions into a `ClientSession` and checks that what the session sends equals
//! what the recorded client sent (spec login-handshake L1 to L11, tolerance as the notes say).
//!
//! Two recordings: a run of the Python bot against the stock server (the session must reproduce it, down to the
//! bytes of every login-script packet and of the chunk request lists), and the stock game client's session cap12
//! (user-paced, so only the login script is compared). Both skip when `.local/captures/` lacks them.

mod common;

use common::{Message, Replay, Row, config_from, decode_rows, load_connection};
use pz_net::session::character::{build_request, parse_request};
use pz_net::{Phase, PlayerReport, SessionEvent};
use pz_protocol::Direction;
use std::collections::BTreeMap;

const BOT_CAPTURE: &str = "net-20261105T001105Z-9762e3";
const STOCK_CAPTURE: &str = "cap12";

/// Packets of the login script, in the order the script sends them.
const SCRIPT_TYPES: [u16; 11] = [1, 43, 4, 2, 194, 294, 218, 5, 3, 6, 0];
/// Packets whose body holds a clock reading and so differs between runs (spec: times are on the sender's clock).
const CLOCK_TYPES: [u16; 2] = [3, 100];

fn replay(
	name: &str,
	with_checksums: bool,
) -> Option<(Vec<Row>, Replay)> {
	let rows = load_connection(name, 0)?;
	let mut replay = Replay::new(config_from(&rows, with_checksums));
	replay.play(&rows);
	Some((rows, replay))
}

fn script_messages<'a>(messages: impl Iterator<Item = &'a Message>) -> Vec<&'a Message> {
	messages.filter(|m| SCRIPT_TYPES.contains(&m.type_id())).collect()
}

fn first_of_each_type(messages: Vec<&Message>) -> Vec<&Message> {
	let mut seen = std::collections::BTreeSet::new();
	messages.into_iter().filter(|m| seen.insert(m.type_id())).collect()
}

fn phases(replay: &Replay) -> Vec<Phase> {
	replay
		.events
		.iter()
		.filter_map(|(_, e)| match e {
			SessionEvent::PhaseChanged(phase) => Some(*phase),
			_ => None,
		})
		.collect()
}

fn assert_same_script(
	recorded: &[&Message],
	ours: &[&Message],
) {
	let ids = |list: &[&Message]| list.iter().map(|m| m.type_id()).collect::<Vec<_>>();
	assert_eq!(
		ids(ours),
		ids(recorded),
		"the login script sends the same packets in the same order"
	);
	for (ours, recorded) in ours.iter().zip(recorded) {
		let id = recorded.type_id();
		assert_eq!(ours.reliability, recorded.reliability, "type {id} reliability");
		assert_eq!(ours.channel, recorded.channel, "type {id} channel");
		if !CLOCK_TYPES.contains(&id) {
			assert_eq!(ours.body(), recorded.body(), "type {id} body");
		}
	}
}

#[test]
fn the_session_reproduces_the_python_bots_login_script_byte_for_byte() {
	let Some((rows, replay)) = replay(BOT_CAPTURE, false) else {
		eprintln!("skipped: capture {BOT_CAPTURE} is not on this machine");
		return;
	};
	let recorded = decode_rows(&rows, Direction::ClientToServer);
	let ours = &replay.sent;
	let recorded = script_messages(recorded.game_messages());
	let ours = script_messages(ours.game_messages());
	assert_eq!(
		recorded.len(),
		15,
		"login, echo, profile, queue, 3 requests, 5 sets, create, done, connect"
	);
	assert_same_script(&recorded, &ours);
}

#[test]
fn the_session_asks_for_the_same_chunks_in_the_same_lists_as_the_bot() {
	let Some((rows, replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	let lists = |messages: &common::StreamDecoder| -> Vec<Vec<u8>> {
		messages.game_messages().filter(|m| m.type_id() == 41).map(|m| m.body().to_vec()).collect()
	};
	let recorded = lists(&decode_rows(&rows, Direction::ClientToServer));
	let ours = lists(&replay.sent);
	assert!(recorded.len() >= 5, "the recording asks for 169 chunks in 5 lists");
	assert_eq!(&ours[..5], &recorded[..5], "the first wave: 40, 40, 40, 40 and 9 requests");
}

#[test]
fn the_session_walks_the_phases_in_order_and_ends_in_the_world() {
	let Some((_, replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	assert_eq!(
		phases(&replay),
		vec![
			Phase::LoggingIn,
			Phase::FetchingCharacters,
			Phase::Queued,
			Phase::Downloading,
			Phase::CreatingCharacter,
			Phase::EnteringWorld,
			Phase::InWorld,
		]
	);
}

#[test]
fn the_events_carry_what_the_recording_holds() {
	let Some((rows, replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	let events: Vec<&SessionEvent> = replay.events.iter().map(|(_, e)| e).collect();
	let regions: Vec<_> = events
		.iter()
		.filter_map(|e| match e {
			SessionEvent::SpawnRegion {
				name,
				..
			} => name.clone(),
			_ => None,
		})
		.collect();
	assert_eq!(regions.len(), 4, "four spawn regions (spec L7)");
	assert!(regions.contains(&"Muldraugh, KY".to_owned()));
	let details = replay.session.details().expect("the connection details decode");
	assert_eq!(details.map, "Muldraugh, KY");
	assert_eq!(details.max_players, 32);
	let sets: Vec<u8> = events
		.iter()
		.filter_map(|e| match e {
			SessionEvent::DataSetComplete {
				set,
				..
			} => Some(*set),
			_ => None,
		})
		.collect();
	assert_eq!(sets, vec![0, 1, 2, 3, 4, 5]);
	assert!(events.iter().any(|e| matches!(
		e,
		SessionEvent::QueueAnswer {
			enter_now: true,
			..
		}
	)));
	let placed = events.iter().find_map(|e| match e {
		SessionEvent::CharacterPlaced {
			x,
			y,
			z,
		} => Some((*x, *y, *z)),
		_ => None,
	});
	let (x, y, _) = placed.expect("the server placed the character");
	assert_eq!((x.fract(), y.fract()), (0.5, 0.5), "a tile centre (spec L10)");
	// The recorded client's first player update shows the same position.
	let recorded = decode_rows(&rows, Direction::ClientToServer);
	let update = recorded.game_messages().find(|m| m.type_id() == 13).unwrap();
	assert_eq!(&update.body()[3..7], &x.to_be_bytes());
}

#[test]
fn every_chunk_asked_for_arrives_and_every_packet_is_counted() {
	let Some((rows, replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	assert_eq!(replay.session.chunks_requested(), 169);
	let loaded =
		replay.events.iter().filter(|(_, e)| matches!(e, SessionEvent::ChunkLoaded { .. })).count();
	let recorded = decode_rows(&rows, Direction::ServerToClient);
	let by_type: BTreeMap<u16, u64> = common::count_by_type(recorded.game_messages());
	assert_eq!(
		replay.session.packet_counts().by_type,
		by_type,
		"the transport hands up every packet once"
	);
	assert_eq!(replay.session.packet_counts().failed, 0, "no decode errors");
	assert!(loaded >= 160, "the chunks that completed within the recording: {loaded}");
}

#[test]
fn the_session_acknowledges_every_datagram_of_the_server_within_the_ack_window() {
	let Some((rows, replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	let server = decode_rows(&rows, Direction::ServerToClient);
	let last_time = rows.last().unwrap().time;
	let acknowledged: std::collections::BTreeSet<u32> =
		replay.sent.acknowledged.iter().flat_map(|(_, numbers)| numbers.iter().copied()).collect();
	for &(time, number) in &server.data_numbers {
		if time + 20 < last_time {
			assert!(
				acknowledged.contains(&number),
				"datagram {number} at {time} ms is acknowledged"
			);
		}
	}
	let received_at: BTreeMap<u32, u64> =
		server.data_numbers.iter().map(|&(t, n)| (n, t)).collect();
	let late = replay
		.sent
		.acknowledged
		.iter()
		.flat_map(|(sent_at, numbers)| numbers.iter().map(move |n| (sent_at, n)))
		.filter(|(sent_at, n)| received_at.get(n).is_some_and(|&t| **sent_at > t + 12))
		.count();
	assert_eq!(
		late, 0,
		"no acknowledgement later than the 10 ms window (spec T9.5) plus the timer step"
	);
}

#[test]
fn the_session_reproduces_the_stock_clients_login_script() {
	let Some((rows, replay)) = replay(STOCK_CAPTURE, true) else {
		eprintln!("skipped: capture {STOCK_CAPTURE} is not on this machine");
		return;
	};
	let recorded = decode_rows(&rows, Direction::ClientToServer);
	let recorded_script = script_messages(recorded.game_messages());
	let ours = script_messages(replay.sent.game_messages());
	// The stock client interleaves the request packets with its checksum and requests; compare each type's first
	// packet, in the order of first appearance among the types both sides send.
	let mut recorded_first = first_of_each_type(recorded_script);
	let mut ours_first = first_of_each_type(ours);
	let order = |m: &&Message| m.type_id();
	recorded_first.sort_by_key(order);
	ours_first.sort_by_key(order);
	assert_same_script(&recorded_first, &ours_first);
	assert!(matches!(replay.session.phase(), Phase::InWorld));
}

#[test]
fn the_create_request_of_every_recording_reads_and_builds_back_to_the_same_bytes() {
	for name in [STOCK_CAPTURE, "cap10", "cap11", BOT_CAPTURE] {
		let Some(rows) = load_connection(name, 0) else {
			continue;
		};
		let sent = decode_rows(&rows, Direction::ClientToServer);
		let Some(request) = sent.game_messages().find(|m| m.type_id() == 5) else {
			continue;
		};
		let spec = parse_request(request.body()).unwrap_or_else(|e| panic!("{name}: {e}"));
		assert_eq!(build_request(&spec).unwrap(), request.body(), "{name}");
	}
}

#[test]
fn a_refused_login_ends_with_the_reason_and_the_disconnect() {
	// probe-login connection 0 logs in with the client version 41.78.16 (spec L12.1).
	let Some(rows) = load_connection("probe-login", 0) else {
		eprintln!("skipped: capture probe-login is not on this machine");
		return;
	};
	let mut replay = Replay::new(config_from(&rows, false));
	replay.play(&rows);
	let events: Vec<&SessionEvent> = replay.events.iter().map(|(_, e)| e).collect();
	assert!(events.contains(&&SessionEvent::Denied {
		reason: "ClientVersionMismatch##41.78.16##42.22.0".to_owned()
	}));
	assert!(events.contains(&&SessionEvent::Closed(pz_net::session::CloseReason::ServerClosed)));
	assert_eq!(replay.session.phase(), Phase::Denied);
}

#[test]
fn walking_sends_the_state_changes_and_faster_updates_the_bot_sends() {
	let Some((_, mut replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	let (x, y, _) = replay.session.position();
	let before = replay.sent.messages.len();
	let start = replay.now;
	replay.session.walk_to(x + 4.0, y);
	replay.advance_to(start + 1000);
	replay.advance_to(start + 4000);
	let sent = &replay.sent.messages[before..];
	let ids = |id: u16| sent.iter().filter(|m| m.is_game() && m.type_id() == id).count();
	assert_eq!(ids(87), 3, "walking started, walking stopped, standing again");
	let updates: Vec<&Message> = sent.iter().filter(|m| m.is_game() && m.type_id() == 13).collect();
	// 2.5 s of walking at one update per 0.2 s, then 1.5 s standing at one per 0.4 s.
	assert!((14..=20).contains(&updates.len()), "{} player updates in 4 s", updates.len());
	let moving_flags = 0x4100u16.to_be_bytes();
	assert!(updates.iter().any(|m| m.body().windows(2).any(|w| w == moving_flags)));
	let (after, _, _) = replay.session.position();
	assert!((after - (x + 4.0)).abs() < 1e-6, "the walk ends at the target");
}

/// A host that simulates its own player reports it: the session sends that place and moving state (the state packets when the movement
/// starts and stops, the updates at the walking rate) and walks nothing itself.
#[test]
fn a_reported_player_is_sent_as_the_host_simulated_it() {
	let Some((_, mut replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	let (x, y, z) = replay.session.position();
	let before = replay.sent.messages.len();
	let start = replay.now;
	let moving = PlayerReport {
		moving: true,
		speed: 4.2,
		running: true,
		walk_speed_variable: 0.8,
		..PlayerReport::standing_at(x + 1.5, y, z, 0.0)
	};
	replay.session.report_player(moving);
	replay.advance_to(start + 1000);
	assert_eq!(
		replay.session.position(),
		(x + 1.5, y, z),
		"the session does not walk a reported player"
	);
	replay.session.report_player(PlayerReport::standing_at(x + 1.5, y, z, 0.0));
	replay.advance_to(start + 2000);
	let sent = &replay.sent.messages[before..];
	let states = sent.iter().filter(|m| m.is_game() && m.type_id() == 87).count();
	assert_eq!(states, 3, "movement started, movement stopped, standing again");
	let updates: Vec<&Message> = sent.iter().filter(|m| m.is_game() && m.type_id() == 13).collect();
	let reported_x =
		|message: &Message| f32::from_be_bytes(message.body()[3..7].try_into().expect("x"));
	assert!(updates.len() >= 5, "{} player updates in 2 s", updates.len());
	assert!(
		updates.iter().all(|m| (f64::from(reported_x(m)) - (x + 1.5)).abs() < 1e-3),
		"every update carries the host's place"
	);
	let speed_of =
		|message: &Message| f32::from_be_bytes(message.body()[23..27].try_into().expect("speed"));
	assert!(
		updates.iter().any(|m| (speed_of(m) - 4.2).abs() < 1e-6),
		"the moving updates carry the host's speed"
	);
}

/// A frame loop on a 144 Hz display steps the walk every 6.94 ms. Counted in whole milliseconds that is 6 and 7 in turn, so the player
/// would move by a different step on almost every frame; given the real length of the frame it moves by the same step each time.
#[test]
fn the_walk_covers_the_real_seconds_it_is_given_in_equal_steps() {
	let Some((_, mut replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	let (x, y, _) = replay.session.position();
	replay.session.walk_to(x + 50.0, y);
	let frame_seconds = 1.0 / 144.0;
	let mut steps = Vec::new();
	let mut last = x;
	for _ in 0..144 {
		replay.session.update_walking(replay.now, frame_seconds);
		let (at, _, _) = replay.session.position();
		steps.push(at - last);
		last = at;
	}
	let first = steps[0];
	assert!(first > 0.0, "the player walks");
	assert!(steps.iter().all(|step| (step - first).abs() < 1e-9), "every frame steps the same");
	assert!((last - x - 1.6).abs() < 1e-9, "a second of frames is a second of walking");
}

#[test]
fn leaving_sends_the_disconnect_notification_last() {
	let Some((_, mut replay)) = replay(BOT_CAPTURE, false) else {
		return;
	};
	let at = replay.now;
	replay.session.leave(at + 1);
	replay.advance_to(at + 20);
	let last = replay.sent.messages.last().unwrap();
	assert_eq!(last.payload, vec![0x15]);
	assert_eq!(last.reliability, pz_protocol::Reliability::ReliableOrdered);
	assert!(
		replay
			.events
			.iter()
			.any(|(_, e)| matches!(e, SessionEvent::Closed(pz_net::session::CloseReason::Left)))
	);
}
