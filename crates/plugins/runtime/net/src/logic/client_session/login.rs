//! The login script, step by step (spec login-handshake L1, L2, L4 to L12): what the session sends and what it waits
//! for in each phase. One function per step.

use pz_protocol::fields::TableValue;
use pz_protocol::messages::character::PlayerConnect;
use pz_protocol::messages::character::{LoadProfileReply, LoadProfileRequest};
use pz_protocol::messages::checksum::{ChecksumReport, ChecksumVerdict};
use pz_protocol::messages::downloads::{
	DATA_SET_CONNECTION_DETAILS, DataDownload, DataRequest, TYPE_PART_ACK, TYPE_PART_DATA,
	TYPE_REQUEST,
};
use pz_protocol::messages::login::{AccessDenied, Login, LoginQueueDone, LoginQueueReply};
use pz_protocol::messages::notices::Kicked;
use pz_protocol::messages::world::SpawnRegion;
use pz_protocol::streams::ConnectionDetails;
use pz_protocol::{Message, Packet};

use crate::logic::client_session::character::{build_request, placed_position};
use crate::logic::client_session::config::AUTH_TYPE_PASSWORD;
use crate::logic::client_session::events::{CloseReason, Phase, SessionEvent};
use crate::logic::client_session::{ClientSession, ids};

/// Saved-character slots the script asks about before giving up (the bot asks slots 0 to 3).
const SAVED_CHARACTER_SLOTS: u8 = 4;
/// Queue answer kind 1: enter now (spec L9).
const QUEUE_ENTER_NOW: u8 = 1;
/// Data sets the client asks for after the queue, in order (spec L4.4).
const FIRST_REQUESTED_SET: u8 = 1;
const LAST_REQUESTED_SET: u8 = 5;

impl ClientSession {
	/// Step 1: the transport is connected; send the login (spec L2).
	pub(super) fn on_connected(&mut self) {
		self.emit(SessionEvent::Connected);
		self.set_phase(Phase::LoggingIn);
		let login = Login {
			username: self.config.user.clone(),
			password_hash: self.config.password_field.clone(),
			client_version: self.config.client_version.clone(),
			auth_type: AUTH_TYPE_PASSWORD,
		};
		self.send_message(ids::LOGIN, &Message::Login(login));
	}

	/// Routes a decoded server packet to the step that waits for it.
	pub(super) fn react(
		&mut self,
		type_id: u16,
		packet: &Packet,
	) {
		match packet {
			Packet::Decoded {
				message,
				..
			} => self.react_to_message(message, packet),
			Packet::NoCodec {
				body,
			} => self.react_to_raw(type_id, body),
			Packet::Failed {
				..
			} => {}
		}
	}

	fn react_to_message(
		&mut self,
		message: &Message,
		packet: &Packet,
	) {
		match message {
			Message::SpawnRegion(region) => self.on_spawn_region(region),
			Message::DataDownload(download) => self.on_download(download),
			Message::LoadProfileReply(reply) => self.on_saved_character(reply),
			Message::LoginQueueReply(reply) => self.on_queue_reply(reply),
			Message::ChecksumVerdict(verdict) => self.on_checksum_verdict(verdict),
			Message::CreatePlayerReply(_) => self.on_character_created(packet),
			Message::PlayerConnected(connected) => self.on_player_connected(connected),
			Message::AccessDenied(denied) => self.on_access_denied(denied),
			Message::Kicked(kicked) => self.on_kicked(kicked),
			Message::ChunkPiece(piece) => self.on_chunk_piece(piece),
			_ => {}
		}
	}

	fn react_to_raw(
		&mut self,
		type_id: u16,
		body: &[u8],
	) {
		match type_id {
			ids::CHUNKS_NOT_REQUIRED => self.on_chunks_not_required(body),
			ids::CHUNK_NOT_READY => self.chunks.on_not_ready(),
			_ => {}
		}
	}

	fn on_spawn_region(
		&mut self,
		region: &SpawnRegion,
	) {
		let name = region.table.entries.iter().find_map(|(key, value)| match (key, value) {
			(TableValue::Text(key), TableValue::Text(name)) if key == "name" => Some(name.clone()),
			_ => None,
		});
		if let Some(name) = &name {
			self.regions.push(name.clone());
		}
		self.emit(SessionEvent::SpawnRegion {
			index: region.index,
			name,
		});
	}

	/// Step 2: the connection details arrive in parts. When set 0 is whole, echo it and ask for the saved
	/// characters (spec L4.5, L8).
	fn on_download(
		&mut self,
		download: &DataDownload,
	) {
		let update = self.downloads.on_message(download);
		if let Some(set) = update.acknowledge {
			let ack = DataRequest {
				kind: TYPE_PART_ACK,
				data_set: set,
			};
			self.send_message(ids::DATA_DOWNLOAD, &Message::DataRequest(ack));
		}
		let Some(set) = update.completed else {
			return;
		};
		self.emit(SessionEvent::DataSetComplete {
			set,
			bytes: self.downloads.received_bytes(set),
		});
		if set == DATA_SET_CONNECTION_DETAILS {
			self.on_details_complete();
		} else if self.phase == Phase::Downloading && set == self.next_data_set {
			self.request_next_data_set();
		}
	}

	fn on_details_complete(&mut self) {
		let Some(bytes) = self.downloads.connection_details_bytes() else {
			return;
		};
		if let Ok((details, _)) = ConnectionDetails::read_prefix(&bytes) {
			self.emit(SessionEvent::DetailsReceived(Box::new(details.clone())));
			self.details = Some(details);
		}
		let echo = DataRequest {
			kind: TYPE_PART_DATA,
			data_set: DATA_SET_CONNECTION_DETAILS,
		};
		self.send_message(ids::DATA_DOWNLOAD, &Message::DataRequest(echo));
		self.set_phase(Phase::FetchingCharacters);
		self.next_profile_slot = 0;
		self.ask_saved_character();
	}

	fn ask_saved_character(&mut self) {
		let request = LoadProfileRequest {
			slot: self.next_profile_slot,
		};
		self.send_message(ids::LOAD_PROFILE, &Message::LoadProfileRequest(request));
	}

	/// Step 3: a saved-character answer; ask the next slot while characters exist, then ask for a queue place.
	fn on_saved_character(
		&mut self,
		reply: &LoadProfileReply,
	) {
		if self.phase != Phase::FetchingCharacters || reply.slot != self.next_profile_slot {
			return;
		}
		let exists = reply.saved.is_some();
		self.emit(SessionEvent::SavedCharacter {
			slot: reply.slot,
			exists,
		});
		if let Some(saved) = &reply.saved {
			self.saved_characters.insert(reply.slot, (saved.x, saved.y, saved.z));
		}
		self.next_profile_slot += 1;
		if exists && self.next_profile_slot < SAVED_CHARACTER_SLOTS {
			self.ask_saved_character();
			return;
		}
		self.set_phase(Phase::Queued);
		self.send_message(ids::LOGIN_QUEUE, &Message::BodylessRequest);
	}

	/// Step 4: the queue lets us in (kind 1) or tells us our place (kind 2, wait).
	fn on_queue_reply(
		&mut self,
		reply: &LoginQueueReply,
	) {
		let enter_now = reply.kind == QUEUE_ENTER_NOW;
		self.emit(SessionEvent::QueueAnswer {
			enter_now,
			place: reply.status.as_ref().map(|s| s.place),
		});
		if !enter_now || self.phase != Phase::Queued {
			return;
		}
		match self.config.checksums.clone() {
			Some(digests) => {
				self.set_phase(Phase::Checking);
				let report = ChecksumReport::Totals {
					lua: digests.lua,
					script: digests.script,
					animation: digests.animation,
				};
				self.send_message(ids::CHECKSUM, &Message::ChecksumReport(report));
			}
			None => self.start_requests(),
		}
	}

	fn on_checksum_verdict(
		&mut self,
		verdict: &ChecksumVerdict,
	) {
		let ChecksumVerdict::Totals {
			lua_ok,
			script_ok,
			animation_ok,
		} = verdict
		else {
			return;
		};
		let accepted = [lua_ok, script_ok, animation_ok].iter().all(|flag| flag.is_set());
		self.emit(SessionEvent::ChecksumVerdict {
			accepted,
		});
		if self.phase != Phase::Checking {
			return;
		}
		if accepted {
			self.start_requests();
		} else {
			self.finish(Phase::Closed, CloseReason::ChecksumRejected);
		}
	}

	/// Step 5: the three body-less requests, then data sets 1 to 5 one after the other (spec L1.10, L1.11).
	fn start_requests(&mut self) {
		self.set_phase(Phase::Downloading);
		for type_id in [ids::ISO_REGION_REQUEST, ids::RADIO_DATA_REQUEST, ids::FISHING_DATA_REQUEST]
		{
			self.send_message(type_id, &Message::BodylessRequest);
		}
		self.next_data_set = FIRST_REQUESTED_SET;
		self.ask_data_set();
	}

	fn ask_data_set(&mut self) {
		let request = DataRequest {
			kind: TYPE_REQUEST,
			data_set: self.next_data_set,
		};
		self.send_message(ids::DATA_DOWNLOAD, &Message::DataRequest(request));
		if self.downloads.is_complete(self.next_data_set) {
			self.request_next_data_set();
		}
	}

	fn request_next_data_set(&mut self) {
		if self.next_data_set >= LAST_REQUESTED_SET {
			self.create_or_resume_character();
			return;
		}
		self.next_data_set += 1;
		self.ask_data_set();
	}

	/// Step 6: resume a saved character in our slot, or ask the server to create one (spec L10).
	fn create_or_resume_character(&mut self) {
		let slot = self.config.character.slot;
		if let Some(&(x, y, z)) = self.saved_characters.get(&slot) {
			self.place_character(x, y, z);
			self.finish_queue_and_enter();
			return;
		}
		self.set_phase(Phase::CreatingCharacter);
		if let Ok(body) = build_request(&self.config.character) {
			self.send_body(ids::CREATE_PLAYER, &body);
		}
	}

	fn on_character_created(
		&mut self,
		packet: &Packet,
	) {
		if self.phase != Phase::CreatingCharacter {
			return;
		}
		let Some((x, y, z)) = packet.encode_body().ok().and_then(|body| placed_position(&body))
		else {
			return;
		};
		self.place_character(x, y, z);
		self.finish_queue_and_enter();
	}

	fn place_character(
		&mut self,
		x: f32,
		y: f32,
		z: f32,
	) {
		self.spawn = Some((x, y, z));
		self.player = crate::logic::client_session::movement::Movement::at(
			f64::from(x),
			f64::from(y),
			f64::from(z),
			self.config.walk_speed,
		);
		self.emit(SessionEvent::CharacterPlaced {
			x,
			y,
			z,
		});
	}

	/// Step 7: report the loading time and connect the player (spec L1.14, L1.15).
	fn finish_queue_and_enter(&mut self) {
		let loading_ms = i64::try_from(self.now.saturating_sub(self.started)).unwrap_or(i64::MAX);
		self.send_message(
			ids::LOGIN_QUEUE_DONE,
			&Message::LoginQueueDone(LoginQueueDone {
				loading_ms,
			}),
		);
		let connect = PlayerConnect {
			slot: self.config.character.slot,
			view_range: self.config.view_range,
			extra_flags: 0,
		};
		self.send_message(ids::PLAYER_CONNECT, &Message::PlayerConnect(connect));
		self.set_phase(Phase::EnteringWorld);
	}

	fn on_access_denied(
		&mut self,
		denied: &AccessDenied,
	) {
		self.set_phase(Phase::Denied);
		self.emit(SessionEvent::Denied {
			reason: denied.reason.clone(),
		});
	}

	fn on_kicked(
		&mut self,
		kicked: &Kicked,
	) {
		self.set_phase(Phase::Kicked);
		self.emit(SessionEvent::Kicked {
			description: kicked.description.clone(),
			reason: kicked.reason.clone(),
		});
	}
}
