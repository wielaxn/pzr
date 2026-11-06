//! The player entering the world and what the server answers once it is in (spec login-handshake L11,
//! packets-first-set P2, P3 and simulation-ownership).

use pz_protocol::fields::Flag;
use pz_protocol::messages::character::PlayerConnect;
use pz_protocol::messages::chunks::{
	CHUNK_PIECE_BYTES, ChunkObjectStateRequest, ChunkPiece, ChunkRequest, ChunkRequestList,
};
use pz_protocol::messages::player::PlayerUpdate;
use pz_protocol::messages::world::{ClockSync, Scoreboard, ScoreboardEntry, TimeSync};
use pz_protocol::messages::zombies::ZombieList;
use pz_protocol::{Message, Writer};

use crate::clock::Millis;
use crate::server::events::{ServerEventKind, ServerPhase};
use crate::server::options::MissingChunk;
use crate::server::session::schedule::{Periodic, Source};
use crate::server::session::{ServerEnv, ServerSession};
use crate::session::ids;

/// Time of day in hours when the stock server sent its first clock sync, 5.59 s after the connection (cap12, spec
/// packets-first-set P2.6: 9.2685).
const TIME_OF_DAY_AT_FIRST_SYNC_HOURS: f64 = 9.2685;
/// Seconds after the connection of that first sync.
const FIRST_SYNC_AFTER_SECONDS: f64 = 5.59;
/// Game hours that pass per real second: 9.3134 at 15.70 s against 9.2685 at 5.59 s (cap12, P2.6).
const GAME_HOURS_PER_REAL_SECOND: f64 = (9.3134 - 9.2685) / (15.70 - 5.59);
const HOURS_PER_DAY: f64 = 24.0;
const NANOS_PER_MILLI: i64 = 1_000_000;
/// Scoreboard ping the stub reports for every player (spec P2.9 saw 0).
const SCOREBOARD_PING: i16 = 0;

impl ServerSession {
	/// Step 8: the player connect (spec L11). The world state of the player goes out at once, in the recorded order,
	/// and the packets that repeat start.
	pub(super) fn on_player_connect(
		&mut self,
		now: Millis,
		env: &ServerEnv,
		connect: &PlayerConnect,
	) {
		if self.phase < ServerPhase::Created {
			self.unexpected(ids::PLAYER_CONNECT, "before the player was created");
			return;
		}
		if self.phase == ServerPhase::InWorld {
			self.unexpected(ids::PLAYER_CONNECT, "the player is in the world already");
			return;
		}
		self.slot = connect.slot;
		self.set_phase(ServerPhase::InWorld);
		for packet in env.content.entry_packets() {
			self.send_body(packet.type_id, packet.body.clone());
		}
		self.schedule.start_world(now);
		let user = self.user.clone().unwrap_or_default();
		self.events
			.push_back(ServerEventKind::EnteredWorld { user });
	}

	/// Time sync (spec P2.7): the client's clock comes back with the server's filled in. The stock client sends it in
	/// the same millisecond as the player connect and just before it, so it is valid once the player exists.
	pub(super) fn on_time_sync(&mut self, now: Millis, sync: &TimeSync) {
		if !self.require_player_created(ids::TIME_SYNC) {
			return;
		}
		let server_time = i64::try_from(now)
			.unwrap_or(0)
			.saturating_mul(NANOS_PER_MILLI);
		let answer = TimeSync {
			client_time: sync.client_time,
			server_time,
		};
		self.send_message(ids::TIME_SYNC, &Message::TimeSync(answer));
	}

	/// A player update (spec P1.1): the server keeps the position and has no reply.
	pub(super) fn on_player_update(&mut self, update: &PlayerUpdate) {
		if self.require_in_world(ids::PLAYER_UPDATE) {
			self.position = Some((update.x, update.y, update.z));
		}
	}

	/// Scoreboard request (spec P2.9): every user connected now. Sent together with the time sync, so valid once the
	/// player exists.
	pub(super) fn on_scoreboard_request(&mut self, env: &ServerEnv) {
		if !self.require_player_created(ids::SCOREBOARD) {
			return;
		}
		let players = env
			.accounts
			.online_users()
			.map(|user| ScoreboardEntry {
				username: user.to_owned(),
				display_name: user.to_owned(),
				ping: SCOREBOARD_PING,
			})
			.collect();
		self.send_message(
			ids::SCOREBOARD,
			&Message::Scoreboard(Scoreboard { players }),
		);
	}

	/// A list of chunk requests (spec P3.1): each chunk is answered in pieces of at most 1,000 bytes (P3.2).
	pub(super) fn on_chunk_requests(&mut self, env: &ServerEnv, list: &ChunkRequestList) {
		if !self.require_admitted(ids::CHUNK_REQUESTS) {
			return;
		}
		let mut not_required = Vec::new();
		for request in &list.requests {
			let stream = env.content.chunk(request.chunk_x, request.chunk_y);
			match stream.or_else(|| stand_in(env)) {
				Some(stream) => self.send_chunk(request.number, stream),
				None => self.answer_missing_chunk(env, request, &mut not_required),
			}
		}
		if !not_required.is_empty() {
			self.send_not_required(&not_required);
		}
	}

	fn answer_missing_chunk(
		&mut self,
		env: &ServerEnv,
		request: &ChunkRequest,
		not_required: &mut Vec<i32>,
	) {
		if env.options.missing_chunk == MissingChunk::NotRequired {
			not_required.push(request.number);
		}
	}

	fn send_chunk(&mut self, request: i32, stream: &[u8]) {
		let total_length = i32::try_from(stream.len()).unwrap_or(i32::MAX);
		let piece_count =
			i32::try_from(stream.len().div_ceil(CHUNK_PIECE_BYTES)).unwrap_or(i32::MAX);
		for (index, data) in stream.chunks(CHUNK_PIECE_BYTES).enumerate() {
			let piece = ChunkPiece {
				request,
				piece_count,
				piece_index: i32::try_from(index).unwrap_or(i32::MAX),
				total_length,
				offset: i32::try_from(index * CHUNK_PIECE_BYTES).unwrap_or(i32::MAX),
				data: data.to_vec(),
			};
			self.send_message(ids::CHUNK_DATA, &Message::ChunkPiece(piece));
		}
	}

	/// "Not required" (spec P3.1, source only): a count, then the request numbers.
	fn send_not_required(&mut self, numbers: &[i32]) {
		let mut writer = Writer::new();
		writer.count_i32(numbers.len(), "chunks not required");
		for &number in numbers {
			writer.i32(number);
		}
		if let Ok(body) = writer.finish() {
			self.send_body(ids::CHUNKS_NOT_REQUIRED, body);
		}
	}

	/// A chunk object-state request (spec P3.7): the chunks that have recorded state get their packets; the others
	/// get nothing, as in the captures (87 answers for several hundred chunks).
	pub(super) fn on_chunk_state_request(
		&mut self,
		env: &ServerEnv,
		request: &ChunkObjectStateRequest,
	) {
		if !self.require_admitted(ids::CHUNK_STATE_REQUEST) {
			return;
		}
		for &(chunk_x, chunk_y) in &request.chunks {
			for body in env.content.chunk_states(chunk_x, chunk_y) {
				self.send_body(ids::CHUNK_STATE_REPLY, body.clone());
			}
		}
	}

	/// Sends one repeating packet that came due.
	pub(super) fn send_periodic(&mut self, now: Millis, env: &ServerEnv, due: Periodic) {
		match due.source {
			Source::ClockSync => {
				let sync = clock_sync(now, env.world_started);
				self.send_message(due.type_id, &Message::ClockSync(sync));
			}
			Source::EmptyZombieList => {
				let list = ZombieList { owned: Vec::new() };
				self.send_message(due.type_id, &Message::ZombieList(list));
			}
			Source::Content => {
				if let Some(body) = env.content.periodic_body(due.type_id) {
					self.send_body(due.type_id, body.to_vec());
				}
			}
		}
	}

	fn require_player_created(&mut self, type_id: u16) -> bool {
		let created = self.phase >= ServerPhase::Created;
		if !created {
			self.unexpected(type_id, "before the player was created");
		}
		created
	}

	fn require_in_world(&mut self, type_id: u16) -> bool {
		let in_world = self.phase == ServerPhase::InWorld;
		if !in_world {
			self.unexpected(type_id, "before entering the world");
		}
		in_world
	}
}

fn stand_in<'a>(env: &ServerEnv<'a>) -> Option<&'a [u8]> {
	(env.options.missing_chunk == MissingChunk::StandIn)
		.then(|| env.content.stand_in_chunk())
		.flatten()
}

/// The clock sync for `now`: the time of day moves at the rate the stock server's did (cap12), from the moment the
/// world clock started. Nights survived stay 0.
fn clock_sync(now: Millis, world_started: Millis) -> ClockSync {
	let seconds = now.saturating_sub(world_started) as f64 / 1000.0;
	let hours = TIME_OF_DAY_AT_FIRST_SYNC_HOURS
		+ (seconds - FIRST_SYNC_AFTER_SECONDS) * GAME_HOURS_PER_REAL_SECOND;
	ClockSync {
		fast_forward: Flag::new(false),
		time_of_day: hours.rem_euclid(HOURS_PER_DAY) as f32,
		nights_survived: 0,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_clock_reads_9_2685_at_the_time_of_the_stock_servers_first_sync() {
		let sync = clock_sync(5_590, 0);
		assert!((f64::from(sync.time_of_day) - 9.2685).abs() < 1e-3);
	}

	#[test]
	fn the_clock_wraps_at_midnight() {
		let sync = clock_sync(4_000_000, 0);
		assert!(sync.time_of_day >= 0.0 && sync.time_of_day < 24.0);
	}
}
