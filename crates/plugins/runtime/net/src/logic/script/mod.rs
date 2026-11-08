//! The server half of one client's session as rules: the login script and the first minutes in the world
//! (spec `login-handshake.md` L1 to L12, `simulation-ownership.md`).
//!
//! A [`Talk`] is one client's components borrowed for the length of one packet, with the places the rules write their replies and
//! notices to. It holds no state of its own: the session's state lives in the components of the session entity, and what the server
//! sends that comes from the world is a [`ContentAsk`] that the content builder answers.
//!
//! - `dispatch`: which rule a packet goes to, and which packets are absorbed or cannot be answered yet.
//! - `login`: the script from the login packet to "queue done".
//! - `world`: the player connect, the answers once the player is in, and the chunks.

mod dispatch;
mod login;
mod world;

use std::net::SocketAddrV4;

use pz_protocol::game::packet_info;
use pz_protocol::{DecodeStatus, Message, Packet};

use crate::logic::schedule::Schedule;
use crate::types::account_book::AccountBook;
use crate::types::clock::Millis;
use crate::types::content::ServerContent;
use crate::types::events::{LeftReason, ServerEvent, ServerEventKind, ServerPhase};
use crate::types::options::ServerOptions;
use crate::types::reply::{ContentAsk, Reply, ReplyKind};

/// Types the stock client sends although the packet table does not list the server as their handler: the game-entity message (301),
/// seen three times client to server in cap12 and in the stub run of harness `net_stub_client`.
const SENT_BY_CLIENT_DESPITE_TABLE: [u16; 1] = [301];

/// The session components of one client, borrowed.
pub struct Standing<'a> {
	pub phase: &'a mut ServerPhase,
	pub user: &'a mut Option<String>,
	pub slot: &'a mut u8,
	pub position: &'a mut Option<(f32, f32, f32)>,
	pub schedule: &'a mut Schedule,
	pub leaving: &'a mut Option<LeftReason>,
}

/// What a rule reads from the server around the session.
pub struct ScriptEnv<'a> {
	pub options: &'a ServerOptions,
	pub accounts: &'a mut AccountBook,
	/// Asked only to create the player: that answer decides whether the session moves on, so the rule cannot wait for the builder.
	pub content: &'a dyn ServerContent,
}

/// One client during one packet: its components, the server around it and the lists to write to.
pub struct Talk<'a> {
	pub client: SocketAddrV4,
	pub standing: Standing<'a>,
	pub env: ScriptEnv<'a>,
	pub replies: &'a mut Vec<Reply>,
	pub events: &'a mut Vec<ServerEvent>,
}

impl Talk<'_> {
	/// Takes one game packet from the client.
	pub fn handle_packet(
		&mut self,
		now: Millis,
		type_id: u16,
		body: &[u8],
		packet: &Packet,
	) {
		if packet.status() == DecodeStatus::Failed {
			self.note(ServerEventKind::DecodeError {
				type_id,
			});
			return;
		}
		if !handled_by_server(type_id) {
			self.unexpected(type_id, "no server handler for this type");
			return;
		}
		if *self.standing.phase == ServerPhase::AwaitingLogin {
			self.handle_before_login(type_id, packet);
		} else if *self.standing.phase == ServerPhase::Refused {
			self.unexpected(type_id, "after the login was refused");
		} else {
			self.dispatch(now, type_id, body, packet);
		}
	}

	/// The client is gone: its user can log in again.
	pub fn on_left(&mut self) {
		if let Some(user) = self.standing.user.take() {
			self.env.accounts.release(&user);
		}
	}

	fn handle_before_login(
		&mut self,
		type_id: u16,
		packet: &Packet,
	) {
		match packet {
			Packet::Decoded {
				message: Message::Login(login),
				..
			} => self.on_login(login),
			_ => self.unexpected(type_id, "before the login"),
		}
	}

	fn set_phase(
		&mut self,
		phase: ServerPhase,
	) {
		if *self.standing.phase != phase {
			*self.standing.phase = phase;
			self.note(ServerEventKind::PhaseChanged(phase));
		}
	}

	fn note(
		&mut self,
		kind: ServerEventKind,
	) {
		self.events.push(ServerEvent {
			client: self.client,
			kind,
		});
	}

	fn unexpected(
		&mut self,
		type_id: u16,
		why: &'static str,
	) {
		self.note(ServerEventKind::Unexpected {
			type_id,
			why,
		});
	}

	fn unanswered(
		&mut self,
		type_id: u16,
	) {
		self.note(ServerEventKind::Unanswered {
			type_id,
		});
	}

	fn reply(
		&mut self,
		kind: ReplyKind,
	) {
		self.replies.push(Reply {
			client: self.client,
			kind,
		});
	}

	fn ask(
		&mut self,
		ask: ContentAsk,
	) {
		self.reply(ReplyKind::Ask(ask));
	}

	fn send_message(
		&mut self,
		type_id: u16,
		message: Message,
	) {
		self.reply(ReplyKind::Message(type_id, message));
	}

	fn send_body(
		&mut self,
		type_id: u16,
		body: Vec<u8>,
	) {
		self.reply(ReplyKind::Body(type_id, body));
	}
}

/// True when the server handles this type: the packet table says so, or the stock client is known to send it.
fn handled_by_server(type_id: u16) -> bool {
	SENT_BY_CLIENT_DESPITE_TABLE.contains(&type_id)
		|| packet_info(type_id).is_some_and(|info| info.handled_by.contains('S'))
}
