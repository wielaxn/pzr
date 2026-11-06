//! The login script from the server's side (spec login-handshake L1 to L12): one function per step.

use pz_protocol::Message;
use pz_protocol::fields::Flag;
use pz_protocol::messages::character::{LoadProfileReply, LoadProfileRequest};
use pz_protocol::messages::checksum::{ChecksumReport, ChecksumVerdict};
use pz_protocol::messages::downloads::{
	DataDownload, DataRequest, DownloadContent, TYPE_PART_ACK, TYPE_PART_DATA, TYPE_REQUEST,
};
use pz_protocol::messages::login::{AccessDenied, Login, LoginQueueDone, LoginQueueReply};

use crate::clock::Millis;
use crate::server::events::{ServerEventKind, ServerPhase};
use crate::server::session::{ServerEnv, ServerSession};
use crate::session::ids;

/// Queue answer kind 1: enter now (spec L9). The stub never queues anyone.
const QUEUE_ENTER_NOW: u8 = 1;
/// Parts of a data set hold at most this many bytes, and a set under it is sent whole (spec L4.1, L4.2).
const DOWNLOAD_PART_BYTES: usize = 1024;
/// The loading time the server answers to "queue done" (spec L9: 0).
const QUEUE_DONE_ANSWER_MS: i64 = 0;

impl ServerSession {
	/// Step 1: the login packet (spec L2). Accepted: the spawn regions and the connection details follow at once
	/// (spec L1.3, L1.4). Refused: the reason, then the owner disconnects (spec L12).
	pub(super) fn on_login(&mut self, _now: Millis, env: &mut ServerEnv, login: &Login) {
		match env.accounts.admit(env.options, login) {
			Ok(user) => self.accept_login(env, user),
			Err(refusal) => self.refuse_login(&login.username, refusal.reason_text()),
		}
	}

	fn accept_login(&mut self, env: &ServerEnv, user: String) {
		self.user = Some(user.clone());
		self.events
			.push_back(ServerEventKind::LoginAccepted { user });
		self.set_phase(ServerPhase::LoggedIn);
		for body in env.content.spawn_regions() {
			self.send_body(ids::SPAWN_REGION, body.clone());
		}
		self.send_data_set(env, 0);
	}

	fn refuse_login(&mut self, user: &str, reason: String) {
		self.events.push_back(ServerEventKind::LoginDenied {
			user: user.to_owned(),
			reason: reason.clone(),
		});
		self.send_message(
			ids::ACCESS_DENIED,
			&Message::AccessDenied(AccessDenied { reason }),
		);
		self.set_phase(ServerPhase::Refused);
		self.close_requested = true;
	}

	/// Step 3: a saved-character question. The stub keeps no saved characters, so the answer is always "none"
	/// (spec L8).
	pub(super) fn on_profile_request(&mut self, request: &LoadProfileRequest) {
		let reply = LoadProfileReply {
			slot: request.slot,
			saved: None,
		};
		self.send_message(ids::LOAD_PROFILE, &Message::LoadProfileReply(reply));
	}

	/// The body-less requests of the script: the login queue (step 4) and, once admitted, the three data requests
	/// (spec L1.10).
	pub(super) fn on_script_request(&mut self, env: &ServerEnv, type_id: u16) {
		if type_id == ids::LOGIN_QUEUE {
			self.on_queue_request();
		} else if type_id == ids::MOD_DATA_REQUEST {
			self.absorb_or_leave_unanswered(type_id);
		} else if !self.require_admitted(type_id) {
			// already reported as unexpected
		} else if type_id == ids::ISO_REGION_REQUEST {
			for body in env.content.region_updates() {
				self.send_body(ids::ISO_REGION_DATA, body.clone());
			}
		} else if type_id == ids::RADIO_DATA_REQUEST {
			self.send_content(type_id, env.content.radio_data());
		} else if type_id == ids::FISHING_DATA_REQUEST {
			self.send_content(type_id, env.content.fishing_data());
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
		self.send_message(ids::LOGIN_QUEUE, &Message::LoginQueueReply(reply));
		if self.phase == ServerPhase::LoggedIn {
			self.set_phase(ServerPhase::Admitted);
		}
	}

	/// Steps 5: a data-set request (spec L4.4). The echo of set 0 and the part acknowledgements are absorbed: the
	/// server sends ahead without waiting, and no set here is above the size where the stock server waits (L4.3).
	pub(super) fn on_data_request(&mut self, env: &ServerEnv, request: &DataRequest) {
		match request.kind {
			TYPE_REQUEST => {
				if self.require_admitted(ids::DATA_DOWNLOAD) {
					self.send_data_set(env, request.data_set);
				}
			}
			TYPE_PART_DATA | TYPE_PART_ACK => {}
			_ => self.unexpected(ids::DATA_DOWNLOAD, "unknown download request kind"),
		}
	}

	/// The checksum report (spec L5). The stub accepts any digests, the shortcut the spec names: kind 1 is
	/// answered with three true flags.
	pub(super) fn on_checksum_report(&mut self, report: &ChecksumReport) {
		if !self.require_admitted(ids::CHECKSUM) {
			return;
		}
		if let ChecksumReport::Totals { .. } = report {
			let verdict = ChecksumVerdict::Totals {
				lua_ok: Flag::new(true),
				script_ok: Flag::new(true),
				animation_ok: Flag::new(true),
			};
			self.send_message(ids::CHECKSUM, &Message::ChecksumVerdict(verdict));
		}
	}

	/// Step 6: the create-player request (spec L10). Answered with the content's saved player.
	pub(super) fn on_create_player(&mut self, env: &ServerEnv, body: &[u8]) {
		if !self.require_admitted(ids::CREATE_PLAYER) {
			return;
		}
		let Some(reply) = env.content.new_player(body) else {
			self.unanswered(ids::CREATE_PLAYER);
			return;
		};
		self.slot = body.first().copied().unwrap_or(0);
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
		self.send_message(ids::LOGIN_QUEUE_DONE, &Message::LoginQueueDone(answer));
	}

	// ---- helpers

	/// Data requests, checksums and chunk lists are valid only after the login queue request (spec L6).
	pub(super) fn require_admitted(&mut self, type_id: u16) -> bool {
		let admitted = self.phase >= ServerPhase::Admitted;
		if !admitted {
			self.unexpected(type_id, "before the login queue request");
		}
		admitted
	}

	fn send_content(&mut self, type_id: u16, body: Option<&[u8]>) {
		match body {
			Some(body) => self.send_body(type_id, body.to_vec()),
			None => self.unanswered(type_id),
		}
	}

	/// Sends a data set: whole when it is under 1,024 bytes, otherwise in parts of 1,024 (spec L4.1, L4.2).
	fn send_data_set(&mut self, env: &ServerEnv, set: u8) {
		let Some(bytes) = env.content.data_set(set) else {
			self.unanswered(ids::DATA_DOWNLOAD);
			return;
		};
		for download in download_messages(set, bytes) {
			self.send_message(ids::DATA_DOWNLOAD, &Message::DataDownload(download));
		}
	}
}

/// The download messages that carry a data set.
fn download_messages(set: u8, bytes: &[u8]) -> Vec<DataDownload> {
	if bytes.len() < DOWNLOAD_PART_BYTES {
		return vec![DataDownload {
			data_set: set,
			content: DownloadContent::Whole(bytes.to_vec()),
		}];
	}
	let total = i32::try_from(bytes.len()).unwrap_or(i32::MAX);
	bytes
		.chunks(DOWNLOAD_PART_BYTES)
		.enumerate()
		.map(|(index, part)| DataDownload {
			data_set: set,
			content: DownloadContent::Part {
				total,
				offset: i32::try_from(index * DOWNLOAD_PART_BYTES).unwrap_or(i32::MAX),
				data: part.to_vec(),
			},
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_set_of_133350_bytes_goes_out_in_131_parts_like_the_stock_server() {
		let parts = download_messages(0, &vec![0; 133_350]);
		assert_eq!(parts.len(), 131);
		let DownloadContent::Part {
			total,
			offset,
			data,
		} = &parts[130].content
		else {
			panic!("a part");
		};
		assert_eq!((*total, *offset, data.len()), (133_350, 133_120, 230));
	}

	#[test]
	fn a_set_under_1024_bytes_goes_out_whole() {
		let parts = download_messages(2, &[1, 2]);
		assert_eq!(parts.len(), 1);
		assert_eq!(parts[0].content, DownloadContent::Whole(vec![1, 2]));
	}
}
