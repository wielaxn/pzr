//! The player entering the world and what the server answers once it is in (spec login-handshake L11, packets-first-set P2, P3 and
//! simulation-ownership).

use pz_protocol::Message;
use pz_protocol::messages::character::PlayerConnect;
use pz_protocol::messages::chunks::{ChunkObjectStateRequest, ChunkRequestList};
use pz_protocol::messages::player::PlayerUpdate;
use pz_protocol::messages::world::{Scoreboard, ScoreboardEntry, TimeSync};

use super::Talk;
use crate::logic::client_session::ids;
use crate::types::clock::Millis;
use crate::types::events::{ServerEventKind, ServerPhase};
use crate::types::reply::ContentAsk;

const NANOS_PER_MILLI: i64 = 1_000_000;
/// Scoreboard ping the stub reports for every player (spec P2.9 saw 0).
const SCOREBOARD_PING: i16 = 0;

impl Talk<'_> {
	/// Step 8: the player connect (spec L11). The world state of the player goes out at once, in the recorded order, and the packets that
	/// repeat start.
	pub(super) fn on_player_connect(
		&mut self,
		now: Millis,
		connect: &PlayerConnect,
	) {
		if *self.standing.phase < ServerPhase::Created {
			self.unexpected(ids::PLAYER_CONNECT, "before the player was created");
			return;
		}
		if *self.standing.phase == ServerPhase::InWorld {
			self.unexpected(ids::PLAYER_CONNECT, "the player is in the world already");
			return;
		}
		*self.standing.slot = connect.slot;
		self.set_phase(ServerPhase::InWorld);
		self.ask(ContentAsk::EntryPackets);
		self.standing.schedule.start_world(now);
		let user = self.standing.user.clone().unwrap_or_default();
		self.note(ServerEventKind::EnteredWorld {
			user,
		});
	}

	/// Time sync (spec P2.7): the client's clock comes back with the server's filled in. The stock client sends it in the same
	/// millisecond as the player connect and just before it, so it is valid once the player exists.
	pub(super) fn on_time_sync(
		&mut self,
		now: Millis,
		sync: &TimeSync,
	) {
		if !self.require_player_created(ids::TIME_SYNC) {
			return;
		}
		let server_time = i64::try_from(now).unwrap_or(0).saturating_mul(NANOS_PER_MILLI);
		let answer = TimeSync {
			client_time: sync.client_time,
			server_time,
		};
		self.send_message(ids::TIME_SYNC, Message::TimeSync(answer));
	}

	/// A player update (spec P1.1): the server keeps the position and has no reply.
	pub(super) fn on_player_update(
		&mut self,
		update: &PlayerUpdate,
	) {
		if self.require_in_world(ids::PLAYER_UPDATE) {
			*self.standing.position = Some((update.x, update.y, update.z));
		}
	}

	/// Scoreboard request (spec P2.9): every user connected now. Sent together with the time sync, so valid once the player exists.
	pub(super) fn on_scoreboard_request(&mut self) {
		if !self.require_player_created(ids::SCOREBOARD) {
			return;
		}
		let players = self
			.env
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
			Message::Scoreboard(Scoreboard {
				players,
			}),
		);
	}

	/// A list of chunk requests (spec P3.1): each chunk is answered in pieces of at most 1,000 bytes (P3.2).
	pub(super) fn on_chunk_requests(
		&mut self,
		list: &ChunkRequestList,
	) {
		if self.require_admitted(ids::CHUNK_REQUESTS) {
			self.ask(ContentAsk::Chunks(list.requests.clone()));
		}
	}

	/// A chunk object-state request (spec P3.7): the chunks that have recorded state get their packets; the others get nothing, as in
	/// the captures (87 answers for several hundred chunks).
	pub(super) fn on_chunk_state_request(
		&mut self,
		request: &ChunkObjectStateRequest,
	) {
		if self.require_admitted(ids::CHUNK_STATE_REQUEST) {
			self.ask(ContentAsk::ChunkStates(request.chunks.clone()));
		}
	}

	fn require_player_created(
		&mut self,
		type_id: u16,
	) -> bool {
		let created = *self.standing.phase >= ServerPhase::Created;
		if !created {
			self.unexpected(type_id, "before the player was created");
		}
		created
	}

	fn require_in_world(
		&mut self,
		type_id: u16,
	) -> bool {
		let in_world = *self.standing.phase == ServerPhase::InWorld;
		if !in_world {
			self.unexpected(type_id, "before entering the world");
		}
		in_world
	}
}
