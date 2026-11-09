//! The script from "player connected" on: the entry packets, the player update every 0.4 s, walking, and the chunk
//! requests (spec login-handshake L11, packets-first-set P1 and P3; numbers from the bot in `BOT.md`).

use pz_protocol::Message;
use pz_protocol::fields::{Flag, StateTable, StateValue, StringMap};
use pz_protocol::messages::character::PlayerConnected;
use pz_protocol::messages::chunks::ChunkPiece;
use pz_protocol::messages::player::{CharacterState, PlayerUpdate, RadioFrequencies, SkillLevels};
use pz_protocol::messages::world::TimeSync;

use crate::logic::client_session::events::{Phase, SessionEvent};
use crate::logic::client_session::movement::MoveChange;
use crate::logic::client_session::{ClientSession, ids};
use crate::types::clock::Millis;

/// The "speed" field of player updates while walking (2.18 in cap12).
const MOVING_SPEED_FIELD: f32 = 2.181;
/// Animation flags while standing and walking (cap12).
const FLAGS_STANDING: u16 = 0x4000;
const FLAGS_MOVING: u16 = 0x4100;
/// Animation variable ids: idle speed 0, walk injury 1, walk speed 2 (cap12).
const VARIABLES_STANDING: [(u8, f32); 1] = [(0, 0.01)];
const VARIABLES_MOVING: [(u8, f32); 2] = [(VARIABLE_WALK_INJURY, 0.0), (VARIABLE_WALK_SPEED, 0.8)];
const VARIABLE_WALK_INJURY: u8 = 1;
const VARIABLE_WALK_SPEED: u8 = 2;
/// Prediction kind 0: the plain position update.
const PREDICTION_PLAIN: u8 = 0;
/// No vehicle hit the player.
const NO_VEHICLE: i16 = -1;
/// Character kind 1: a player.
const CHARACTER_KIND_PLAYER: u8 = 1;
/// Names of the two states the player moves between.
const STATE_IDLE: &str = "zombie.ai.states.IdleState";
const STATE_MOVING: &str = "zombie.ai.states.player.PlayerMovementState";
/// State stages: enter 0, exit 2.
const STAGE_ENTER: i32 = 0;
const STAGE_EXIT: i32 = 2;
/// Skill levels sent on entry (the bot's values; the server uses them for movement checks, spec P1.3).
const ENTRY_SNEAK: i32 = 0;
const ENTRY_STRENGTH: i32 = 5;
const ENTRY_FITNESS: i32 = 5;
/// Longest step the walk takes in one update, in seconds (a stalled caller does not teleport the player).
const LONGEST_STEP_SECONDS: f64 = 1.0;
const MILLIS_PER_SECOND: f64 = 1000.0;
const NANOS_PER_MILLI: i64 = 1_000_000;

impl ClientSession {
	/// The server answered the player connect with the own-player form: we are in the world (spec L11).
	pub(super) fn on_player_connected(
		&mut self,
		connected: &PlayerConnected,
	) {
		let PlayerConnected::Own {
			online_id,
			..
		} = connected
		else {
			return;
		};
		if self.phase != Phase::EnteringWorld {
			return;
		}
		self.online_id = Some(*online_id);
		self.set_phase(Phase::InWorld);
		self.emit(SessionEvent::EnteredWorld {
			online_id: *online_id,
		});
		self.send_entry_packets();
	}

	/// What the bot sends on entry, in its order: time sync, scoreboard, skills, radio, mod data, the first player
	/// update and idle state, then the chunk lists.
	fn send_entry_packets(&mut self) {
		let slot = self.config.character.slot;
		let time = TimeSync {
			client_time: self.now as i64 * NANOS_PER_MILLI,
			server_time: 0,
		};
		self.send_message(ids::TIME_SYNC, &Message::TimeSync(time));
		self.send_message(ids::SCOREBOARD, &Message::BodylessRequest);
		let skills = SkillLevels {
			slot,
			sneak: ENTRY_SNEAK,
			strength: ENTRY_STRENGTH,
			fitness: ENTRY_FITNESS,
		};
		self.send_message(ids::SKILL_LEVELS, &Message::SkillLevels(skills));
		let radio = RadioFrequencies {
			slot,
			frequencies: Vec::new(),
		};
		self.send_message(ids::RADIO_FREQUENCIES, &Message::RadioFrequencies(radio));
		self.send_message(ids::MOD_DATA_REQUEST, &Message::BodylessRequest);
		self.send_player_update();
		self.send_state(STATE_IDLE, STAGE_ENTER, StateTable::default());
		self.last_tick = self.now;
		if self.config.request_chunks {
			let (x, y) = (self.player.x as f32, self.player.y as f32);
			self.chunks.want_chunks_around(self.now, x, y);
		}
	}

	/// The seconds from the last walk step to `now`, on the whole-millisecond clock of the session.
	pub(super) fn seconds_since_last_tick(
		&self,
		now: Millis,
	) -> f64 {
		now.saturating_sub(self.last_tick) as f64 / MILLIS_PER_SECOND
	}

	/// Runs once per update while in the world: walk, send the update when due, keep the chunks coming.
	pub(super) fn tick_in_world(
		&mut self,
		walked_seconds: f64,
	) {
		if self.phase != Phase::InWorld {
			return;
		}
		self.last_tick = self.now;
		let change = self.player.advance(walked_seconds.clamp(0.0, LONGEST_STEP_SECONDS));
		self.announce(change);
		if self.player_update_is_due() {
			self.send_player_update();
		}
		if self.config.request_chunks {
			self.keep_chunks_coming();
		}
	}

	/// Tells the server that the player started or stopped moving.
	pub(super) fn announce(
		&mut self,
		change: Option<MoveChange>,
	) {
		match change {
			Some(MoveChange::Started) => self.announce_walk_started(),
			Some(MoveChange::Stopped) => self.announce_walk_stopped(),
			None => {}
		}
	}

	fn announce_walk_started(&mut self) {
		let parameters = self.walking_parameters();
		self.send_state(STATE_MOVING, STAGE_ENTER, parameters);
		self.send_player_update();
	}

	fn announce_walk_stopped(&mut self) {
		let parameters = self.walking_parameters();
		self.send_state(STATE_MOVING, STAGE_EXIT, parameters);
		self.send_state(STATE_IDLE, STAGE_ENTER, StateTable::default());
		self.send_player_update();
	}

	/// The state parameters of the walking state: sprint and run, off for a player the session walks itself (cap12).
	fn walking_parameters(&self) -> StateTable {
		let (running, sprinting) = self
			.player
			.reported
			.map_or((false, false), |report| (report.running, report.sprinting));
		let flag = |name: &str, on: bool| {
			(StateValue::Text(name.to_owned()), StateValue::Flag(Flag::new(on)))
		};
		StateTable {
			entries: vec![flag("sprint", sprinting), flag("run", running)],
		}
	}

	fn player_update_is_due(&self) -> bool {
		let gap = if self.player.moving {
			self.config.update_moving
		} else {
			self.config.update_idle
		};
		self.last_update_sent.is_none_or(|sent| self.now.saturating_sub(sent) >= gap)
	}

	fn send_player_update(&mut self) {
		let moving = self.player.moving;
		let update = PlayerUpdate {
			player: i16::from(self.config.character.slot),
			prediction_kind: PREDICTION_PLAIN,
			x: self.player.x as f32,
			y: self.player.y as f32,
			z: self.player.z as f32,
			direction: self.player.facing as f32,
			move_direction: if moving {
				self.player.move_direction as f32
			} else {
				0.0
			},
			speed: if moving {
				self.player.reported.map_or(MOVING_SPEED_FIELD, |report| report.speed as f32)
			} else {
				0.0
			},
			distance: 0,
			path_target: None,
			flags: if moving {
				FLAGS_MOVING
			} else {
				FLAGS_STANDING
			},
			variables: self.animation_variables(),
			disconnected: Flag::new(false),
			hit_vehicle: NO_VEHICLE,
		};
		self.send_message(ids::PLAYER_UPDATE, &Message::PlayerUpdate(update));
		self.last_update_sent = Some(self.now);
	}

	/// The animation variables the update carries: the idle speed standing, the walk injury and walk speed moving (the values of a
	/// reported player are the host's own).
	fn animation_variables(&self) -> Vec<(u8, f32)> {
		if !self.player.moving {
			return VARIABLES_STANDING.to_vec();
		}
		match self.player.reported {
			Some(report) => {
				vec![
					(VARIABLE_WALK_INJURY, report.walk_injury),
					(VARIABLE_WALK_SPEED, report.walk_speed_variable),
				]
			}
			None => VARIABLES_MOVING.to_vec(),
		}
	}

	fn send_state(
		&mut self,
		state: &str,
		stage: i32,
		params: StateTable,
	) {
		let message = CharacterState {
			x: self.player.x as f32,
			y: self.player.y as f32,
			z: self.player.z as f32,
			character: i16::from(self.config.character.slot),
			character_kind: CHARACTER_KIND_PLAYER,
			state: state.to_owned(),
			sub_state: Flag::new(false),
			params,
			events: StringMap::default(),
			stage,
		};
		self.send_message(ids::CHARACTER_STATE, &Message::CharacterState(message));
	}

	fn keep_chunks_coming(&mut self) {
		if let Some(request) = self.chunks.take_state_request() {
			self.send_message(ids::CHUNK_STATE_REQUEST, &Message::ChunkObjectStateRequest(request));
		}
		if let Some(list) = self.chunks.next_list(self.now) {
			self.send_message(ids::CHUNK_REQUESTS, &Message::ChunkRequestList(list));
		}
		let here = crate::logic::client_session::chunks::chunk_of(
			self.player.x as f32,
			self.player.y as f32,
		);
		if self.chunks.center() != Some(here) {
			let (x, y) = (self.player.x as f32, self.player.y as f32);
			self.chunks.want_chunks_around(self.now, x, y);
		}
		self.chunks.retry_stale(self.now);
	}

	pub(super) fn on_chunk_piece(
		&mut self,
		piece: &ChunkPiece,
	) {
		if let Some((chunk_x, chunk_y)) = self.chunks.on_piece(piece) {
			self.emit(SessionEvent::ChunkLoaded {
				chunk_x,
				chunk_y,
			});
		}
	}

	pub(super) fn on_chunks_not_required(
		&mut self,
		body: &[u8],
	) {
		for (chunk_x, chunk_y) in self.chunks.on_not_required(body) {
			self.emit(SessionEvent::ChunkLoaded {
				chunk_x,
				chunk_y,
			});
		}
	}
}
