//! The client side of a session with a vanilla server: the login script and the first seconds in the world
//! (spec `login-handshake.md`, the bot in `tools/protocol/BOT.md` as the behaviour reference).
//!
//! [`ClientSession`] is a state machine like the transport under it: feed it datagrams and the time, take
//! datagrams to send and [`SessionEvent`]s out. It does what the Python bot does, in the same order:
//! login, the saved-character questions, the login queue, optional checksums, the three body-less requests, data
//! sets 1 to 5, character creation, player connect, then player updates and chunk requests.
//!
//! - [`config`]: what to log in as.
//! - [`events`]: the typed event stream.
//! - [`character`]: the create-player request.
//! - [`password`]: the bcrypt password field.
//! - [`downloads`], [`chunks`], [`movement`]: the parts of the script that keep their own state.
//! - `login` and `world` (private): the script steps before and after entering the world.

pub mod character;
pub mod chunks;
pub mod config;
pub mod downloads;
pub mod events;
pub mod ids;
pub mod movement;
pub mod password;
pub mod report;

mod login;
mod world;

use std::collections::{BTreeMap, VecDeque};

use pz_protocol::game::packet_info;
use pz_protocol::streams::ConnectionDetails;
use pz_protocol::{DecodeStatus, Direction, Message, Packet, Writer};

use crate::logic::transport::{
	ClientTransport, ClientTransportConfig, ConnectionStats, Delivery, TransportEvent,
};
use crate::types::clock::Millis;

pub use character::CharacterSpec;
pub use chunks::{ChunkStats, ChunkTracker};
pub use config::{ChecksumDigests, SessionConfig};
pub use events::{CloseReason, Phase, ReceivedPacket, SessionEvent};
pub use report::PlayerReport;

use downloads::Downloads;
use movement::Movement;

/// Packet counts by type id and by decode status, for the harness.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PacketCounts {
	/// Packets received by type id.
	pub by_type: BTreeMap<u16, u64>,
	/// Packets whose every byte is in a decoded field.
	pub full: u64,
	/// Packets with a decoded prefix and a tail.
	pub partial: u64,
	/// Packets with no codec for their type.
	pub no_codec: u64,
	/// Packets whose codec rejected the body (a decode error).
	pub failed: u64,
}

/// A client talking to a vanilla server.
#[derive(Debug)]
pub struct ClientSession {
	config: SessionConfig,
	transport: ClientTransport,
	phase: Phase,
	now: Millis,
	started: Millis,
	events: VecDeque<SessionEvent>,
	derived: Vec<SessionEvent>,
	downloads: Downloads,
	details: Option<ConnectionDetails>,
	regions: Vec<String>,
	saved_characters: BTreeMap<u8, (f32, f32, f32)>,
	next_profile_slot: u8,
	next_data_set: u8,
	online_id: Option<i16>,
	spawn: Option<(f32, f32, f32)>,
	player: Movement,
	chunks: ChunkTracker,
	last_update_sent: Option<Millis>,
	last_tick: Millis,
	counts: PacketCounts,
}

impl ClientSession {
	/// Starts connecting at `now`; the first datagram is ready at once.
	pub fn new(
		config: SessionConfig,
		now: Millis,
	) -> Self {
		let mut transport_config = ClientTransportConfig::new(config.server, config.guid);
		transport_config.settings = config.transport;
		Self {
			transport: ClientTransport::new(transport_config, now),
			phase: Phase::Connecting,
			now,
			started: now,
			events: VecDeque::new(),
			derived: Vec::new(),
			downloads: Downloads::default(),
			details: None,
			regions: Vec::new(),
			saved_characters: BTreeMap::new(),
			next_profile_slot: 0,
			next_data_set: 0,
			online_id: None,
			spawn: None,
			player: Movement::at(0.0, 0.0, 0.0, config.walk_speed),
			chunks: ChunkTracker::new(config.view_range),
			last_update_sent: None,
			last_tick: now,
			counts: PacketCounts::default(),
			config,
		}
	}

	// ---- inputs and outputs of the state machine

	/// Takes one UDP payload from the server.
	pub fn handle_datagram(
		&mut self,
		now: Millis,
		bytes: &[u8],
	) {
		self.now = now;
		self.transport.handle_datagram(now, bytes);
		self.drain_transport();
		self.publish();
	}

	/// Runs the timers: transport timers, player updates, chunk requests.
	pub fn update(
		&mut self,
		now: Millis,
	) {
		let walked_seconds = self.seconds_since_last_tick(now);
		self.update_walking(now, walked_seconds);
	}

	/// Like [`ClientSession::update`], for a caller that knows the time since its last call more exactly than the whole milliseconds of
	/// `now`: the player walks `walked_seconds`. A frame loop passes the real length of the frame, so the walk does not step by 6 and
	/// 7 milliseconds in turn on a display of 144 Hz.
	pub fn update_walking(
		&mut self,
		now: Millis,
		walked_seconds: f64,
	) {
		self.now = now;
		self.transport.update(now);
		self.drain_transport();
		self.tick_in_world(walked_seconds);
		self.transport.update(now);
		self.drain_transport();
		self.publish();
	}

	/// The next datagram to put on the wire.
	pub fn pop_datagram(&mut self) -> Option<Vec<u8>> {
		self.transport.pop_datagram()
	}

	/// The next event.
	pub fn pop_event(&mut self) -> Option<SessionEvent> {
		self.events.pop_front()
	}

	/// The earliest time [`ClientSession::update`] has work to do. While in the world this is the next player
	/// update or chunk list, so a caller can poll as often as it likes without waiting for this value.
	pub fn next_wake(&self) -> Option<Millis> {
		let transport = self.transport.next_wake();
		let world = (self.phase == Phase::InWorld).then(|| self.now + 20);
		[transport, world].into_iter().flatten().min()
	}

	/// True when something is queued for sending.
	pub fn has_pending_output(&self) -> bool {
		self.transport.has_pending_output()
	}

	/// Tells the server we are leaving.
	pub fn leave(
		&mut self,
		now: Millis,
	) {
		self.now = now;
		self.transport.disconnect(now);
		self.finish(Phase::Closed, CloseReason::Left);
		self.publish();
	}

	// ---- what the session knows

	/// Where the login script stands.
	pub fn phase(&self) -> Phase {
		self.phase
	}

	/// The id the server gave the player, once in the world.
	pub fn online_id(&self) -> Option<i16> {
		self.online_id
	}

	/// The tile position the server placed or restored the character at.
	pub fn spawn(&self) -> Option<(f32, f32, f32)> {
		self.spawn
	}

	/// The player's current position.
	pub fn position(&self) -> (f64, f64, f64) {
		(self.player.x, self.player.y, self.player.z)
	}

	/// True while the player walks toward a target.
	pub fn is_walking(&self) -> bool {
		self.player.moving
	}

	/// The connection details, once downloaded.
	pub fn details(&self) -> Option<&ConnectionDetails> {
		self.details.as_ref()
	}

	/// Names of the spawn regions the server listed.
	pub fn regions(&self) -> &[String] {
		&self.regions
	}

	/// Chunk counters.
	pub fn chunk_stats(&self) -> ChunkStats {
		self.chunks.stats()
	}

	/// Chunks that arrived whole.
	pub fn chunks_loaded(&self) -> usize {
		self.chunks.loaded_count()
	}

	/// Chunks asked for so far.
	pub fn chunks_requested(&self) -> i32 {
		self.chunks.requested_total()
	}

	/// Packets received so far, by type and decode status.
	pub fn packet_counts(&self) -> &PacketCounts {
		&self.counts
	}

	/// Transport counters.
	pub fn transport_stats(&self) -> ConnectionStats {
		self.transport.stats()
	}

	// ---- commands, the same ones the Python bot has

	/// Starts walking in a straight line to a tile position (`Bot.walk_to`).
	pub fn walk_to(
		&mut self,
		x: f64,
		y: f64,
	) {
		self.player.walk_to(x, y);
	}

	/// Sets the walking speed in tiles per second (the stock client walks, runs and sprints).
	pub fn set_walk_speed(
		&mut self,
		speed_tiles_per_second: f64,
	) {
		self.player.set_speed(speed_tiles_per_second);
	}

	/// Gives the session the place and movement of the player the host simulates (a client with a world of its own). From the first report
	/// on the session no longer walks the player itself: it sends what the host reports, announcing the start and the end of a movement
	/// with the state packets and the place with the player update at the usual rate.
	pub fn report_player(
		&mut self,
		report: PlayerReport,
	) {
		// pzr:dev D093 only the start and the end of a movement are announced with state packets, and the player update carries the walk variables only; the other action states of the stock are not announced
		let change = self.player.place(report);
		if self.phase != Phase::InWorld {
			return;
		}
		self.announce(change);
	}

	/// Stops walking (`Bot.stand`).
	pub fn stand(&mut self) {
		self.player.stand();
	}

	/// Sends a Lua client command, the `sendClientCommand` path (`Bot.send_command`, packet 198).
	pub fn send_client_command(
		&mut self,
		module: &str,
		command: &str,
		args: Option<pz_protocol::fields::LuaTable>,
	) {
		use pz_protocol::messages::commands::{ClientCommand, LuaCommand};
		let message = Message::ClientCommand(ClientCommand {
			slot: self.config.character.slot as i8,
			command: LuaCommand {
				module: module.to_owned(),
				command: command.to_owned(),
				args,
			},
		});
		self.send_message(ids::CLIENT_COMMAND, &message);
		self.publish();
	}

	/// Sends any client packet with the delivery the packet table gives its type (`Bot.send_packet`).
	pub fn send_packet(
		&mut self,
		type_id: u16,
		message: &Message,
	) {
		self.send_message(type_id, message);
		self.publish();
	}

	/// Sends raw body bytes as a client packet of the given type.
	pub fn send_raw_packet(
		&mut self,
		type_id: u16,
		body: &[u8],
	) {
		self.send_body(type_id, body);
		self.publish();
	}

	// ---- internals shared by the script files

	fn emit(
		&mut self,
		event: SessionEvent,
	) {
		self.derived.push(event);
	}

	fn publish(&mut self) {
		self.events.extend(self.derived.drain(..));
	}

	fn set_phase(
		&mut self,
		phase: Phase,
	) {
		if self.phase != phase {
			self.phase = phase;
			self.emit(SessionEvent::PhaseChanged(phase));
		}
	}

	fn finish(
		&mut self,
		phase: Phase,
		reason: CloseReason,
	) {
		if !matches!(self.phase, Phase::Denied | Phase::Kicked | Phase::Closed) {
			self.set_phase(phase);
		}
		self.emit(SessionEvent::Closed(reason));
	}

	fn send_message(
		&mut self,
		type_id: u16,
		message: &Message,
	) {
		let mut writer = Writer::new();
		message.write(&mut writer);
		if let Ok(body) = writer.finish() {
			self.send_body(type_id, &body);
		}
	}

	fn send_body(
		&mut self,
		type_id: u16,
		body: &[u8],
	) {
		let delivery = delivery_for(type_id);
		self.transport.send_game(type_id, body, delivery);
	}

	fn drain_transport(&mut self) {
		while let Some(event) = self.transport.pop_event() {
			match event {
				TransportEvent::Connected => self.on_connected(),
				TransportEvent::ConnectFailed(failure) => {
					self.finish(Phase::Closed, CloseReason::ConnectFailed(failure));
				}
				TransportEvent::Game {
					type_id,
					body,
					reliability,
					channel,
				} => self.on_game_packet(type_id, body, reliability, channel),
				TransportEvent::Disconnected => {
					self.finish(Phase::Closed, CloseReason::ServerClosed)
				}
				TransportEvent::TimedOut => self.finish(Phase::Closed, CloseReason::TimedOut),
			}
		}
	}

	fn on_game_packet(
		&mut self,
		type_id: u16,
		body: Vec<u8>,
		reliability: pz_protocol::Reliability,
		channel: Option<u8>,
	) {
		let packet = Packet::decode(Direction::ServerToClient, type_id, &body);
		let status = packet.status();
		self.count_packet(type_id, status);
		let received = ReceivedPacket {
			at: self.now,
			type_id,
			body_len: body.len(),
			status,
			reliability,
			channel,
			packet,
		};
		self.react(type_id, &received.packet);
		self.events.push_back(SessionEvent::Packet(Box::new(received)));
		self.publish();
	}

	fn count_packet(
		&mut self,
		type_id: u16,
		status: DecodeStatus,
	) {
		*self.counts.by_type.entry(type_id).or_insert(0) += 1;
		match status {
			DecodeStatus::Full => self.counts.full += 1,
			DecodeStatus::Partial => self.counts.partial += 1,
			DecodeStatus::NoCodec => self.counts.no_codec += 1,
			DecodeStatus::Failed => self.counts.failed += 1,
		}
	}
}

/// The delivery the packet table gives a type; unknown types are sent reliable.
pub(crate) fn delivery_for(type_id: u16) -> Delivery {
	match packet_info(type_id) {
		Some(info) => Delivery::from_table(info.reliability, info.channel),
		None => Delivery::Reliable,
	}
}
