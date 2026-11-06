//! Which handler a packet goes to once the login was accepted.
//!
//! Every packet the server handles falls in one of four classes: answered by a handler, absorbed (the server takes the
//! client's report and has no reply, as in the captures), unanswered (the stock server has a reply or an effect that
//! needs the world, which the stub lacks; these are the stub's next work items), or unexpected.

use pz_protocol::{Message, Packet};

use crate::clock::Millis;
use crate::server::events::ServerPhase;
use crate::server::session::{ServerEnv, ServerSession};
use crate::session::ids;

/// Client reports the stock server answers with nothing in the captures (it stores them or relays them to other
/// clients): player updates (13, 14), character state (87), mod data request (208), skill levels (209), equipped
/// radio frequencies (210), zombie simulation (46, 47).
const ABSORBED: [u16; 8] = [13, 14, 87, 208, 209, 210, 46, 47];

impl ServerSession {
	/// Routes one decoded packet.
	pub(super) fn dispatch(
		&mut self,
		now: Millis,
		env: &mut ServerEnv,
		type_id: u16,
		body: &[u8],
		packet: &Packet,
	) {
		let Packet::Decoded { message, .. } = packet else {
			self.without_codec(type_id);
			return;
		};
		match message {
			Message::Login(_) => self.unexpected(type_id, "a second login"),
			Message::LoadProfileRequest(request) => self.on_profile_request(request),
			Message::BodylessRequest => self.on_bodyless(env, type_id),
			Message::DataRequest(request) => self.on_data_request(env, request),
			Message::ChecksumReport(report) => self.on_checksum_report(report),
			Message::CreatePlayerRequest(_) => self.on_create_player(env, body),
			Message::LoginQueueDone(_) => self.on_queue_done(),
			Message::PlayerConnect(connect) => self.on_player_connect(now, env, connect),
			Message::ChunkRequestList(list) => self.on_chunk_requests(env, list),
			Message::ChunkObjectStateRequest(request) => self.on_chunk_state_request(env, request),
			Message::TimeSync(sync) => self.on_time_sync(now, sync),
			Message::PlayerUpdate(update) => self.on_player_update(update),
			_ => self.absorb_or_leave_unanswered(type_id),
		}
	}

	/// A body-less request: the login queue and data requests of the script, or the in-world scoreboard.
	fn on_bodyless(&mut self, env: &ServerEnv, type_id: u16) {
		match type_id {
			ids::SCOREBOARD => self.on_scoreboard_request(env),
			_ => self.on_script_request(env, type_id),
		}
	}

	/// A packet with no codec: known to the table, so the stub cannot answer it yet.
	fn without_codec(&mut self, type_id: u16) {
		self.absorb_or_leave_unanswered(type_id);
	}

	/// Once the player exists: the absorbed reports are dropped silently, the rest is recorded as unanswered. The stock
	/// client sends its first reports (skill levels, radio frequencies) in the same millisecond as the player connect, in
	/// either order, so they are valid from the moment the player is created.
	pub(super) fn absorb_or_leave_unanswered(&mut self, type_id: u16) {
		if self.phase < ServerPhase::Created {
			self.unexpected(type_id, "before the player was created");
		} else if !ABSORBED.contains(&type_id) {
			self.unanswered(type_id);
		}
	}
}
