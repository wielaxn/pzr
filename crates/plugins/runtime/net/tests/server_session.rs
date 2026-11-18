//! The server half of a client session on its own, with no transport: packets in, packets and events out. Content is the made-up world
//! of `common::synthetic`, so these tests need no captures (spec login-handshake L1 to L12, packets-first-set P2 and P3,
//! simulation-ownership).
//!
//! The pump runs as the plugin builds it, with two systems of a test plugin standing in for the link: one hands scripted packets to the
//! decoder in place of the link's events, one keeps the packets that would go on the wire.

mod common;

use std::net::{Ipv4Addr, SocketAddrV4};

use common::synthetic;
use pz_entities::{App, Plugin, PluginCtx, PluginKey, ResMut, Runner, deps};
use pz_net::ecs::components::{ClientAddress, LoginPhase, PlayerName, PlayerPosition};
use pz_net::ecs::handoffs::{LinkEvents, WirePackets};
use pz_net::ecs::resources::net_clock::NetClock;
use pz_net::ecs::resources::net_events::NetEvents;
use pz_net::ecs::systems::send_packets::send_packets;
use pz_net::ecs::systems::take_link_events::take_link_events;
use pz_net::logic::transport::PeerEvent;
use pz_net::server::{ServerEventKind, ServerOptions, ServerPhase};
use pz_net::session::character::{CharacterSpec, build_request};
use pz_net::session::ids;
use pz_net::types::events::LeftReason;
use pz_net::types::reply::WirePacket;
use pz_net::{NetPlugin, ReplayContent};
use pz_protocol::fields::Flag;
use pz_protocol::messages::character::{LoadProfileRequest, PlayerConnect};
use pz_protocol::messages::checksum::ChecksumReport;
use pz_protocol::messages::chunks::{ChunkObjectStateRequest, ChunkRequest, ChunkRequestList};
use pz_protocol::messages::downloads::{DataRequest, TYPE_PART_ACK, TYPE_PART_DATA, TYPE_REQUEST};
use pz_protocol::messages::login::{Login, LoginQueueDone};
use pz_protocol::messages::world::TimeSync;
use pz_protocol::{Direction, Message, Packet, Writer};
use pz_stages::SimStage;

const CLIENT: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 50001);
const OTHER_CLIENT: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 50002);

/// The events the test plugin hands to the decoder in place of the link's, and the packets it keeps instead of sending.
#[derive(Default)]
struct Script {
	events: Vec<(SocketAddrV4, PeerEvent)>,
	sent: Vec<WirePacket>,
}

fn scripted_events(mut script: ResMut<Script>) -> LinkEvents {
	LinkEvents(std::mem::take(&mut script.events))
}

fn keep_packets(
	packets: pz_entities::In<WirePackets>,
	mut script: ResMut<Script>,
) {
	script.sent.extend(packets.0.iter().cloned());
}

struct ScriptPlugin;

impl Plugin for ScriptPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![NetPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(Script::default());
		ctx.add_system(SimStage::Net, scripted_events).replaces(take_link_events);
		ctx.add_system(SimStage::Net, keep_packets).replaces(send_packets);
	}
}

struct Rig {
	runner: Runner,
	events: Vec<ServerEventKind>,
	now: u64,
}

fn encode(message: &Message) -> Vec<u8> {
	let mut writer = Writer::new();
	message.write(&mut writer);
	writer.finish().unwrap()
}

fn login(
	user: &str,
	password: &str,
	version: &str,
) -> Message {
	Message::Login(Login {
		username: user.to_owned(),
		password_hash: password.to_owned(),
		client_version: version.to_owned(),
		auth_type: 1,
	})
}

impl Rig {
	fn new() -> Self {
		Self::with_content(synthetic::content())
	}

	fn with_content(content: ReplayContent) -> Self {
		let mut app = App::new(&SimStage::ALL);
		app.add_plugin(NetPlugin::new(ServerOptions::default(), Box::new(content), 0));
		app.add_plugin(ScriptPlugin);
		let mut rig = Self {
			runner: app.finish().expect("the plugins plan"),
			events: Vec::new(),
			now: 0,
		};
		rig.connect(CLIENT);
		rig
	}

	/// A client finishes the connected handshake.
	fn connect(
		&mut self,
		client: SocketAddrV4,
	) {
		self.runner
			.resources
			.write::<Script>()
			.unwrap()
			.events
			.push((client, PeerEvent::Connected));
		self.run_tick();
	}

	fn run_tick(&mut self) -> Vec<WirePacket> {
		self.runner.resources.write::<NetClock>().unwrap().0 = self.now;
		self.runner.tick();
		let mut events = self.runner.resources.write::<NetEvents>().unwrap();
		while let Some(event) = events.pop() {
			if event.kind != ServerEventKind::Connected {
				self.events.push(event.kind);
			}
		}
		drop(events);
		std::mem::take(&mut self.runner.resources.write::<Script>().unwrap().sent)
	}

	/// Sends one packet and returns what the session answered.
	fn send(
		&mut self,
		type_id: u16,
		body: &[u8],
	) -> Vec<WirePacket> {
		self.send_from(CLIENT, type_id, body)
	}

	fn send_from(
		&mut self,
		client: SocketAddrV4,
		type_id: u16,
		body: &[u8],
	) -> Vec<WirePacket> {
		let event = PeerEvent::Game {
			type_id,
			body: body.to_vec(),
			reliability: pz_protocol::Reliability::ReliableOrdered,
			channel: Some(0),
		};
		self.runner.resources.write::<Script>().unwrap().events.push((client, event));
		self.run_tick()
	}

	fn send_message(
		&mut self,
		type_id: u16,
		message: &Message,
	) -> Vec<WirePacket> {
		self.send(type_id, &encode(message))
	}

	fn tick(
		&mut self,
		now: u64,
	) -> Vec<WirePacket> {
		self.now = now;
		self.run_tick()
	}

	/// The client's leaves: the link reports it gone.
	fn disconnect(
		&mut self,
		client: SocketAddrV4,
	) {
		self.runner
			.resources
			.write::<Script>()
			.unwrap()
			.events
			.push((client, PeerEvent::Disconnected));
		self.run_tick();
	}

	fn phase(&self) -> ServerPhase {
		self.part(CLIENT, |world, entity| {
			world.get::<&LoginPhase>(entity).map(|phase| phase.0).ok()
		})
		.expect("a session")
	}

	fn user(&self) -> Option<String> {
		self.part(CLIENT, |world, entity| {
			world.get::<&PlayerName>(entity).map(|name| name.0.clone()).ok()
		})
		.flatten()
	}

	fn position(&self) -> Option<(f32, f32, f32)> {
		self.part(CLIENT, |world, entity| {
			world.get::<&PlayerPosition>(entity).map(|position| position.0).ok()
		})
		.flatten()
	}

	/// Whether the client still has a session: the pump removes a refused client's in the tick that refuses it.
	fn has_session(&self) -> bool {
		self.part(CLIENT, |_, _| Some(())).is_some()
	}

	fn part<T>(
		&self,
		client: SocketAddrV4,
		read: impl Fn(&pz_entities::hecs::World, pz_entities::hecs::Entity) -> Option<T>,
	) -> Option<T> {
		let world = &self.runner.world;
		let entity = world
			.query::<(pz_entities::hecs::Entity, &ClientAddress)>()
			.iter()
			.find(|(_, address)| address.0 == client)
			.map(|(entity, _)| entity)?;
		read(world, entity)
	}

	fn log_in(&mut self) -> Vec<WirePacket> {
		self.send_message(ids::LOGIN, &login("ann", "hash-a", "42.22.0"))
	}

	fn admit(&mut self) {
		self.log_in();
		self.send(ids::LOGIN_QUEUE, &[]);
	}

	fn create_player(&mut self) -> Vec<WirePacket> {
		let request = build_request(&CharacterSpec::new("Ann", "Lee", true)).unwrap();
		self.send(ids::CREATE_PLAYER, &request)
	}

	fn enter_world(&mut self) -> Vec<WirePacket> {
		self.admit();
		self.create_player();
		let connect = PlayerConnect {
			slot: 0,
			view_range: 13,
			extra_flags: 0,
		};
		self.send_message(ids::PLAYER_CONNECT, &Message::PlayerConnect(connect))
	}

	fn unexpected(&self) -> Vec<u16> {
		self.events
			.iter()
			.filter_map(|e| match e {
				ServerEventKind::Unexpected {
					type_id,
					..
				} => Some(*type_id),
				_ => None,
			})
			.collect()
	}

	fn unanswered(&self) -> Vec<u16> {
		self.events
			.iter()
			.filter_map(|e| match e {
				ServerEventKind::Unanswered {
					type_id,
				} => Some(*type_id),
				_ => None,
			})
			.collect()
	}
}

fn ids_of(packets: &[WirePacket]) -> Vec<u16> {
	packets.iter().map(|p| p.type_id).collect()
}

fn decoded(packet: &WirePacket) -> Message {
	let Packet::Decoded {
		message,
		..
	} = Packet::decode(Direction::ServerToClient, packet.type_id, &packet.body)
	else {
		panic!("type {} does not decode", packet.type_id);
	};
	message
}

#[test]
fn an_accepted_login_is_answered_with_the_spawn_regions_and_the_details_in_parts() {
	let mut rig = Rig::new();
	let answered = rig.log_in();
	let mut expected = vec![ids::SPAWN_REGION, ids::SPAWN_REGION];
	expected.extend([ids::DATA_DOWNLOAD; 3]);
	assert_eq!(ids_of(&answered), expected, "3,000 bytes make three parts");
	assert_eq!(rig.phase(), ServerPhase::LoggedIn);
	assert_eq!(rig.user().as_deref(), Some("ann"));
}

#[test]
fn a_version_mismatch_is_refused_with_both_versions_and_the_client_is_removed() {
	let mut rig = Rig::new();
	let answered = rig.send_message(ids::LOGIN, &login("ann", "hash-a", "41.78.16"));
	assert_eq!(ids_of(&answered), vec![ids::ACCESS_DENIED]);
	let Message::AccessDenied(denied) = decoded(&answered[0]) else {
		panic!("access denied");
	};
	assert_eq!(denied.reason, "ClientVersionMismatch##41.78.16##42.22.0");
	assert!(!rig.has_session(), "the refused client's session is gone in the same tick");
	assert!(rig.events.contains(&ServerEventKind::Left(LeftReason::Removed)));
}

#[test]
fn a_wrong_password_field_is_refused_for_an_existing_account() {
	let mut rig = Rig::new();
	rig.log_in();
	rig.disconnect(CLIENT);
	rig.connect(OTHER_CLIENT);
	let body = encode(&login("ann", "other", "42.22.0"));
	let denied = rig.send_from(OTHER_CLIENT, ids::LOGIN, &body).remove(0);
	let Message::AccessDenied(denied) = decoded(&denied) else {
		panic!("access denied");
	};
	assert_eq!(denied.reason, "InvalidUsernamePassword");
}

#[test]
fn a_login_that_does_not_fit_its_layout_is_a_decode_error_and_changes_nothing() {
	let mut rig = Rig::new();
	let answered = rig.send(ids::LOGIN, &[0, 5, b'a']);
	assert!(answered.is_empty());
	assert_eq!(
		rig.events,
		vec![ServerEventKind::DecodeError {
			type_id: ids::LOGIN
		}]
	);
	assert_eq!(rig.phase(), ServerPhase::AwaitingLogin);
}

#[test]
fn anything_before_the_login_is_unexpected() {
	let mut rig = Rig::new();
	let request = LoadProfileRequest {
		slot: 0,
	};
	let answered = rig.send_message(ids::LOAD_PROFILE, &Message::LoadProfileRequest(request));
	assert!(answered.is_empty());
	assert_eq!(rig.unexpected(), vec![ids::LOAD_PROFILE]);
}

#[test]
fn a_saved_character_question_is_answered_none_with_the_slot_echoed() {
	let mut rig = Rig::new();
	rig.log_in();
	let request = LoadProfileRequest {
		slot: 3,
	};
	let answered = rig.send_message(ids::LOAD_PROFILE, &Message::LoadProfileRequest(request));
	assert_eq!(answered[0].body, vec![0, 3], "exists false, slot 3 (spec L8)");
}

#[test]
fn the_queue_lets_the_client_in_at_once() {
	let mut rig = Rig::new();
	rig.log_in();
	let answered = rig.send(ids::LOGIN_QUEUE, &[]);
	assert_eq!(answered[0].body, vec![1], "kind 1: enter now (spec L9)");
	assert_eq!(rig.phase(), ServerPhase::Admitted);
}

#[test]
fn requests_before_the_queue_request_are_unexpected_and_get_no_answer() {
	let mut rig = Rig::new();
	rig.log_in();
	let request = DataRequest {
		kind: TYPE_REQUEST,
		data_set: 1,
	};
	assert!(rig.send_message(ids::DATA_DOWNLOAD, &Message::DataRequest(request)).is_empty());
	assert!(rig.send(ids::RADIO_DATA_REQUEST, &[]).is_empty());
	let list = ChunkRequestList {
		requests: vec![],
	};
	assert!(rig.send_message(ids::CHUNK_REQUESTS, &Message::ChunkRequestList(list)).is_empty());
	assert_eq!(
		rig.unexpected(),
		vec![ids::DATA_DOWNLOAD, ids::RADIO_DATA_REQUEST, ids::CHUNK_REQUESTS]
	);
}

#[test]
fn any_checksum_report_is_accepted_with_three_true_flags() {
	let mut rig = Rig::new();
	rig.admit();
	let report = ChecksumReport::Totals {
		lua: "0".repeat(32),
		script: "1".repeat(32),
		animation: "2".repeat(32),
	};
	let answered = rig.send_message(ids::CHECKSUM, &Message::ChecksumReport(report));
	assert_eq!(answered[0].body, vec![0, 1, 1, 1, 1], "kind 1, three flags (spec L5.2)");
}

#[test]
fn the_three_script_requests_and_the_data_sets_are_answered_from_the_content() {
	let mut rig = Rig::new();
	rig.admit();
	let iso = rig.send(ids::ISO_REGION_REQUEST, &[]);
	assert_eq!(ids_of(&iso), vec![ids::ISO_REGION_DATA; 2]);
	assert_eq!(rig.send(ids::RADIO_DATA_REQUEST, &[])[0].body, synthetic::radio_data());
	assert_eq!(rig.send(ids::FISHING_DATA_REQUEST, &[])[0].body, synthetic::fishing_data());
	let ask = |set| {
		Message::DataRequest(DataRequest {
			kind: TYPE_REQUEST,
			data_set: set,
		})
	};
	let set_1 = rig.send_message(ids::DATA_DOWNLOAD, &ask(1));
	assert_eq!(set_1.len(), 2, "1,500 bytes: parts of 1,024 and 476");
	let set_4 = rig.send_message(ids::DATA_DOWNLOAD, &ask(4));
	assert_eq!(set_4[0].body, vec![2, 4, 4, 4, 4, 4, 4], "type 2 whole data, set 4");
}

#[test]
fn the_echo_of_set_0_and_part_acknowledgements_are_taken_without_a_reply() {
	let mut rig = Rig::new();
	rig.admit();
	for kind in [TYPE_PART_DATA, TYPE_PART_ACK] {
		let echo = DataRequest {
			kind,
			data_set: 0,
		};
		assert!(rig.send_message(ids::DATA_DOWNLOAD, &Message::DataRequest(echo)).is_empty());
	}
	assert!(rig.unexpected().is_empty());
}

#[test]
fn a_recorded_chunk_goes_out_in_pieces_of_1000_bytes_with_the_request_number() {
	let mut rig = Rig::new();
	rig.admit();
	let request = ChunkRequest {
		number: 77,
		chunk_x: synthetic::CHUNK_X,
		chunk_y: synthetic::CHUNK_Y,
		known_crc: 0,
	};
	let list = ChunkRequestList {
		requests: vec![request],
	};
	let answered = rig.send_message(ids::CHUNK_REQUESTS, &Message::ChunkRequestList(list));
	assert_eq!(answered.len(), 3, "2,500 bytes make three pieces (spec P3.2)");
	let mut joined = Vec::new();
	for (index, packet) in answered.iter().enumerate() {
		let Message::ChunkPiece(piece) = decoded(packet) else {
			panic!("chunk piece");
		};
		assert_eq!((piece.request, piece.piece_count, piece.piece_index), (77, 3, index as i32));
		assert_eq!((piece.total_length, piece.offset), (2500, 1000 * index as i32));
		joined.extend(piece.data);
	}
	assert_eq!(joined, synthetic::chunk_stream());
}

#[test]
fn a_chunk_that_was_not_recorded_is_answered_with_the_stand_in() {
	let mut rig = Rig::new();
	rig.admit();
	let request = ChunkRequest {
		number: 5,
		chunk_x: 900,
		chunk_y: 900,
		known_crc: 0,
	};
	let list = ChunkRequestList {
		requests: vec![request],
	};
	let answered = rig.send_message(ids::CHUNK_REQUESTS, &Message::ChunkRequestList(list));
	let Message::ChunkPiece(piece) = decoded(&answered[0]) else {
		panic!("chunk piece");
	};
	assert_eq!((piece.request, piece.total_length), (5, 40), "the smallest recorded chunk");
}

#[test]
fn the_not_required_policy_answers_missing_chunks_with_one_list_of_request_numbers() {
	let mut rig = Rig::new();
	rig.runner.resources.write::<ServerOptions>().unwrap().missing_chunk =
		pz_net::server::MissingChunk::NotRequired;
	rig.admit();
	let requests = (0..3)
		.map(|n| ChunkRequest {
			number: n,
			chunk_x: 900 + n,
			chunk_y: 900,
			known_crc: 0,
		})
		.collect();
	let list = ChunkRequestList {
		requests,
	};
	let answered = rig.send_message(ids::CHUNK_REQUESTS, &Message::ChunkRequestList(list));
	assert_eq!(ids_of(&answered), vec![ids::CHUNKS_NOT_REQUIRED]);
	assert_eq!(answered[0].body, [0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2]);
}

#[test]
fn the_created_player_has_the_slot_of_the_request_and_the_phase_moves_on() {
	let mut rig = Rig::new();
	rig.admit();
	let answered = rig.create_player();
	assert_eq!(ids_of(&answered), vec![ids::CREATE_PLAYER]);
	assert_eq!(answered[0].body[0], 0);
	assert_eq!(rig.phase(), ServerPhase::Created);
	let done = LoginQueueDone {
		loading_ms: 5881,
	};
	let answered = rig.send_message(ids::LOGIN_QUEUE_DONE, &Message::LoginQueueDone(done));
	assert_eq!(answered[0].body, 0i64.to_be_bytes(), "the server answers 0 (spec L9)");
}

#[test]
fn the_player_connect_sends_the_entry_packets_in_order_and_enters_the_world() {
	let mut rig = Rig::new();
	let answered = rig.enter_world();
	assert_eq!(ids_of(&answered), vec![39, ids::PLAYER_CONNECTED, 110]);
	assert_eq!(rig.phase(), ServerPhase::InWorld);
	assert!(rig.events.contains(&ServerEventKind::EnteredWorld {
		user: "ann".to_owned()
	}));
}

#[test]
fn a_player_connect_before_the_player_exists_is_unexpected() {
	let mut rig = Rig::new();
	rig.admit();
	let connect = PlayerConnect {
		slot: 0,
		view_range: 13,
		extra_flags: 0,
	};
	assert!(rig.send_message(ids::PLAYER_CONNECT, &Message::PlayerConnect(connect)).is_empty());
	assert_eq!(rig.unexpected(), vec![ids::PLAYER_CONNECT]);
}

#[test]
fn the_time_sync_comes_back_with_the_server_clock_filled_in() {
	let mut rig = Rig::new();
	rig.enter_world();
	rig.now = 2_000;
	let sync = TimeSync {
		client_time: 336_791_502_596_057,
		server_time: 0,
	};
	let answered = rig.send_message(ids::TIME_SYNC, &Message::TimeSync(sync));
	let Message::TimeSync(reply) = decoded(&answered[0]) else {
		panic!("time sync");
	};
	assert_eq!(reply.client_time, sync.client_time);
	assert_eq!(reply.server_time, 2_000_000_000);
}

#[test]
fn the_scoreboard_lists_the_users_connected() {
	let mut rig = Rig::new();
	rig.enter_world();
	let answered = rig.send(ids::SCOREBOARD, &[]);
	let Message::Scoreboard(board) = decoded(&answered[0]) else {
		panic!("scoreboard");
	};
	assert_eq!(board.players.len(), 1);
	assert_eq!(board.players[0].username, "ann");
}

#[test]
fn chunks_with_recorded_state_get_it_and_the_others_get_nothing() {
	let mut rig = Rig::new();
	rig.enter_world();
	let request = ChunkObjectStateRequest {
		count: 4,
		chunks: vec![(12, 25), (13, 25)],
	};
	let answered =
		rig.send_message(ids::CHUNK_STATE_REQUEST, &Message::ChunkObjectStateRequest(request));
	assert_eq!(ids_of(&answered), vec![ids::CHUNK_STATE_REPLY]);
	assert_eq!(answered[0].body, vec![0, 12, 0, 25, 0xff, 0xff]);
}

#[test]
fn reports_the_server_only_stores_get_no_reply_and_are_not_flagged() {
	let mut rig = Rig::new();
	rig.enter_world();
	for type_id in [13, 87, 209, 210, 208, 46, 47] {
		let body = if type_id == 208 {
			vec![]
		} else {
			vec![0; 4]
		};
		let _ = rig.send(type_id, &body);
	}
	assert!(rig.unanswered().is_empty());
	assert!(rig.unexpected().is_empty(), "nothing unexpected: {:?}", rig.unexpected());
}

#[test]
fn requests_that_need_a_world_are_listed_as_unanswered() {
	let mut rig = Rig::new();
	rig.enter_world();
	let bodies: [(u16, Vec<u8>); 7] = [
		(51, vec![0, 0]),
		(61, vec![0; 8]),
		(134, vec![0; 16]),
		(297, vec![0; 5]),
		(301, vec![0; 14]),
		(198, vec![0xFF, 0, 1, b'm', 0, 1, b'c', 0]),
		(144, vec![0xFF, 2, 0, 1, b's', 0, 1, b'c', 0]),
	];
	for (type_id, body) in bodies {
		let _ = rig.send(type_id, &body);
	}
	assert!(
		!rig.events.iter().any(|e| matches!(e, ServerEventKind::DecodeError { .. })),
		"{:?}",
		rig.events
	);
	let mut unanswered = rig.unanswered();
	unanswered.sort_unstable();
	assert_eq!(unanswered, vec![51, 61, 134, 144, 198, 297, 301]);
}

#[test]
fn a_type_the_server_does_not_handle_is_unexpected() {
	let mut rig = Rig::new();
	rig.enter_world();
	let answered = rig.send(7, &[1, 2, 3]);
	assert!(answered.is_empty());
	assert_eq!(rig.unexpected(), vec![7], "type 7 is handled by clients only");
}

#[test]
fn the_clock_sync_runs_from_the_connection_and_the_player_stats_from_entry() {
	let mut rig = Rig::new();
	rig.log_in();
	assert!(rig.tick(5_000).is_empty());
	let sync = rig.tick(5_600);
	assert_eq!(ids_of(&sync), vec![106]);
	rig.enter_world();
	rig.now = 6_000;
	let health = rig.tick(6_500);
	assert_eq!(ids_of(&health), vec![169], "body-part health every 0.5 s (spec H1)");
	let later = rig.tick(7_000);
	assert_eq!(ids_of(&later), vec![169]);
	assert_eq!(later[0].body, vec![0; 70]);
}

#[test]
fn a_player_update_moves_the_servers_copy_of_the_position_and_is_not_answered() {
	use pz_protocol::messages::player::PlayerUpdate;
	let mut rig = Rig::new();
	rig.enter_world();
	let update = PlayerUpdate {
		player: 0,
		prediction_kind: 0,
		x: 12.5,
		y: 7.25,
		z: 0.0,
		direction: 0.0,
		move_direction: 0.0,
		speed: 0.0,
		distance: 0,
		path_target: None,
		flags: 0x4000,
		variables: vec![(0, 0.01)],
		disconnected: Flag::new(false),
		hit_vehicle: -1,
	};
	assert!(rig.send_message(ids::PLAYER_UPDATE, &Message::PlayerUpdate(update)).is_empty());
	assert_eq!(rig.position(), Some((12.5, 7.25, 0.0)));
}

#[test]
fn the_time_sync_and_scoreboard_the_stock_client_sends_just_before_the_player_connect_are_answered()
{
	let mut rig = Rig::new();
	rig.admit();
	rig.create_player();
	let sync = TimeSync {
		client_time: 5,
		server_time: 0,
	};
	let answered = rig.send_message(ids::TIME_SYNC, &Message::TimeSync(sync));
	assert_eq!(ids_of(&answered), vec![ids::TIME_SYNC]);
	assert_eq!(ids_of(&rig.send(ids::SCOREBOARD, &[])), vec![ids::SCOREBOARD]);
	assert!(rig.unexpected().is_empty());
}

#[test]
fn a_time_sync_before_the_player_exists_is_unexpected() {
	let mut rig = Rig::new();
	rig.admit();
	let sync = TimeSync {
		client_time: 5,
		server_time: 0,
	};
	assert!(rig.send_message(ids::TIME_SYNC, &Message::TimeSync(sync)).is_empty());
	assert_eq!(rig.unexpected(), vec![ids::TIME_SYNC]);
}

#[test]
fn the_first_reports_of_the_stock_client_may_come_before_the_player_connect() {
	let mut rig = Rig::new();
	rig.admit();
	rig.create_player();
	for type_id in [209, 210] {
		let _ = rig.send(type_id, &[0; 13]);
	}
	assert!(rig.unexpected().is_empty(), "{:?}", rig.unexpected());
}
