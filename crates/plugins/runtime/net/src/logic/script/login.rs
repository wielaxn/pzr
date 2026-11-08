//! The login script from the server's side (spec login-handshake L1 to L12): one function per step.

use pz_protocol::Message;
use pz_protocol::fields::Flag;
use pz_protocol::messages::character::{LoadProfileReply, LoadProfileRequest};
use pz_protocol::messages::checksum::{ChecksumReport, ChecksumVerdict};
use pz_protocol::messages::downloads::{DataRequest, TYPE_PART_ACK, TYPE_PART_DATA, TYPE_REQUEST};
use pz_protocol::messages::login::{AccessDenied, Login, LoginQueueDone, LoginQueueReply};

use super::Talk;
use crate::logic::client_session::ids;
use crate::types::events::{LeftReason, ServerEventKind, ServerPhase};
use crate::types::reply::ContentAsk;

/// Queue answer kind 1: enter now (spec L9). The stub never queues anyone.
const QUEUE_ENTER_NOW: u8 = 1;
/// The loading time the server answers to "queue done" (spec L9: 0).
const QUEUE_DONE_ANSWER_MS: i64 = 0;
/// The data set that holds the connection details, sent right after the login is accepted (spec L4).
const CONNECTION_DETAILS_SET: u8 = 0;

impl Talk<'_> {
	/// Step 1: the login packet (spec L2). Accepted: the spawn regions and the connection details follow at once (spec L1.3, L1.4).
	/// Refused: the reason, then the owner disconnects (spec L12).
	pub(super) fn on_login(
		&mut self,
		login: &Login,
	) {
		match self.env.accounts.admit(self.env.options, login) {
			Ok(user) => self.accept_login(user),
			Err(refusal) => self.refuse_login(&login.username, refusal.reason_text()),
		}
	}

	fn accept_login(
		&mut self,
		user: String,
	) {
		*self.standing.user = Some(user.clone());
		self.note(ServerEventKind::LoginAccepted {
			user,
		});
		self.set_phase(ServerPhase::LoggedIn);
		self.ask(ContentAsk::SpawnRegions);
		self.ask(ContentAsk::DataSet(CONNECTION_DETAILS_SET));
	}

	fn refuse_login(
		&mut self,
		user: &str,
		reason: String,
	) {
		self.note(ServerEventKind::LoginDenied {
			user: user.to_owned(),
			reason: reason.clone(),
		});
		self.send_message(
			ids::ACCESS_DENIED,
			Message::AccessDenied(AccessDenied {
				reason,
			}),
		);
		self.set_phase(ServerPhase::Refused);
		*self.standing.leaving = Some(LeftReason::Removed);
	}

	/// Step 3: a saved-character question. The stub keeps no saved characters, so the answer is always "none" (spec L8).
	pub(super) fn on_profile_request(
		&mut self,
		request: &LoadProfileRequest,
	) {
		let reply = LoadProfileReply {
			slot: request.slot,
			saved: None,
		};
		self.send_message(ids::LOAD_PROFILE, Message::LoadProfileReply(reply));
	}

	/// The body-less requests of the script: the login queue (step 4) and, once admitted, the three data requests (spec L1.10).
	pub(super) fn on_script_request(
		&mut self,
		type_id: u16,
	) {
		if type_id == ids::LOGIN_QUEUE {
			self.on_queue_request();
		} else if type_id == ids::MOD_DATA_REQUEST {
			self.absorb_or_leave_unanswered(type_id);
		} else if !self.require_admitted(type_id) {
			// already reported as unexpected
		} else if type_id == ids::ISO_REGION_REQUEST {
			self.ask(ContentAsk::RegionUpdates);
		} else if type_id == ids::RADIO_DATA_REQUEST {
			self.ask(ContentAsk::RadioData);
		} else if type_id == ids::FISHING_DATA_REQUEST {
			self.ask(ContentAsk::FishingData);
		} else {
			self.unexpected(type_id, "a body-less request the script does not make");
		}
	}

	/// Step 4: the queue lets every client in at once (spec L9, kind 1).
	fn on_queue_request(&mut self) {
		let reply = LoginQueueReply {
			kind: QUEUE_ENTER_NOW,
			status: None,
		};
		self.send_message(ids::LOGIN_QUEUE, Message::LoginQueueReply(reply));
		if *self.standing.phase == ServerPhase::LoggedIn {
			self.set_phase(ServerPhase::Admitted);
		}
	}

	/// Steps 5: a data-set request (spec L4.4). The echo of set 0 and the part acknowledgements are absorbed: the server sends ahead
	/// without waiting, and no set here is above the size where the stock server waits (L4.3).
	pub(super) fn on_data_request(
		&mut self,
		request: &DataRequest,
	) {
		match request.kind {
			TYPE_REQUEST => {
				if self.require_admitted(ids::DATA_DOWNLOAD) {
					self.ask(ContentAsk::DataSet(request.data_set));
				}
			}
			TYPE_PART_DATA | TYPE_PART_ACK => {}
			_ => self.unexpected(ids::DATA_DOWNLOAD, "unknown download request kind"),
		}
	}

	/// The checksum report (spec L5). The stub accepts any digests, the shortcut the spec names: kind 1 is answered with three true flags.
	pub(super) fn on_checksum_report(
		&mut self,
		report: &ChecksumReport,
	) {
		if !self.require_admitted(ids::CHECKSUM) {
			return;
		}
		if let ChecksumReport::Totals {
			..
		} = report
		{
			let verdict = ChecksumVerdict::Totals {
				lua_ok: Flag::new(true),
				script_ok: Flag::new(true),
				animation_ok: Flag::new(true),
			};
			self.send_message(ids::CHECKSUM, Message::ChecksumVerdict(verdict));
		}
	}

	/// Step 6: the create-player request (spec L10). Answered with the content's saved player.
	pub(super) fn on_create_player(
		&mut self,
		body: &[u8],
	) {
		if !self.require_admitted(ids::CREATE_PLAYER) {
			return;
		}
		let Some(reply) = self.env.content.new_player(body) else {
			self.unanswered(ids::CREATE_PLAYER);
			return;
		};
		*self.standing.slot = body.first().copied().unwrap_or(0);
		self.send_body(ids::CREATE_PLAYER, reply);
		self.set_phase(ServerPhase::Created);
	}

	/// Step 7: the client reports its loading time and the server frees the queue slot (spec L9).
	pub(super) fn on_queue_done(&mut self) {
		if !self.require_admitted(ids::LOGIN_QUEUE_DONE) {
			return;
		}
		let answer = LoginQueueDone {
			loading_ms: QUEUE_DONE_ANSWER_MS,
		};
		self.send_message(ids::LOGIN_QUEUE_DONE, Message::LoginQueueDone(answer));
	}

	/// Data requests, checksums and chunk lists are valid only after the login queue request (spec L6).
	pub(super) fn require_admitted(
		&mut self,
		type_id: u16,
	) -> bool {
		let admitted = *self.standing.phase >= ServerPhase::Admitted;
		if !admitted {
			self.unexpected(type_id, "before the login queue request");
		}
		admitted
	}
}
