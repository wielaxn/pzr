//! The server half of one client's session: the login script and the first minutes in the world
//! (spec `login-handshake.md` L1 to L12, `simulation-ownership.md`).
//!
//! [`ServerSession`] is a pure state machine like the transport under it: a received game packet and the time go in,
//! packets to send and [`ServerEventKind`]s come out. It never touches a socket and holds no world: what it sends that
//! comes from the world is asked of a [`ServerContent`] (today the REPLAY STUB in [`crate::replay_content`]).
//!
//! - `dispatch`: which handler a packet goes to, and which packets are absorbed or cannot be answered yet.
//! - `login`: the script from the login packet to "queue done".
//! - `world`: the player connect, the answers once the player is in, and the chunks.
//! - `schedule`: the packets the server repeats on its own (clock sync, health, stats).

mod dispatch;
mod login;
mod schedule;
mod world;

use std::collections::VecDeque;

use pz_protocol::game::packet_info;
use pz_protocol::{DecodeStatus, Direction, Message, Packet, Writer};

use crate::clock::Millis;
use crate::server::accounts::AccountBook;
use crate::server::content::ServerContent;
use crate::server::events::{ServerEventKind, ServerPhase};
use crate::server::options::ServerOptions;
use crate::session::delivery_for;
use crate::transport::Delivery;

use schedule::Schedule;

/// A packet the session wants sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outgoing {
	/// Packet type id.
	pub type_id: u16,
	/// The body after the type id.
	pub body: Vec<u8>,
	/// How to send it.
	pub delivery: Delivery,
}

/// What a session reads from the server around it.
pub struct ServerEnv<'a> {
	/// The server's settings.
	pub options: &'a ServerOptions,
	/// Where the world state comes from.
	pub content: &'a dyn ServerContent,
	/// The accounts and the users connected now.
	pub accounts: &'a mut AccountBook,
	/// When the server's world clock started; clients see the same time of day.
	pub world_started: Millis,
}

/// One client, from the connected handshake to the end.
#[derive(Debug)]
pub struct ServerSession {
	phase: ServerPhase,
	user: Option<String>,
	slot: u8,
	position: Option<(f32, f32, f32)>,
	close_requested: bool,
	schedule: Schedule,
	outgoing: VecDeque<Outgoing>,
	events: VecDeque<ServerEventKind>,
}

impl ServerSession {
	/// A session for a client that connected at `now`.
	pub fn new(now: Millis) -> Self {
		Self {
			phase: ServerPhase::AwaitingLogin,
			user: None,
			slot: 0,
			position: None,
			close_requested: false,
			schedule: Schedule::new(now),
			outgoing: VecDeque::new(),
			events: VecDeque::new(),
		}
	}

	/// Where the client stands in the login script.
	pub fn phase(&self) -> ServerPhase {
		self.phase
	}

	/// The user name, once the login was accepted.
	pub fn user(&self) -> Option<&str> {
		self.user.as_deref()
	}

	/// The position of the client's player as its last update reported it.
	pub fn position(&self) -> Option<(f32, f32, f32)> {
		self.position
	}

	/// True after a refusal: the owner sends what is queued and then disconnects the client.
	pub fn wants_to_close(&self) -> bool {
		self.close_requested
	}

	/// The next packet to send.
	pub fn pop_outgoing(&mut self) -> Option<Outgoing> {
		self.outgoing.pop_front()
	}

	/// The next event.
	pub fn pop_event(&mut self) -> Option<ServerEventKind> {
		self.events.pop_front()
	}

	/// The earliest time [`ServerSession::tick`] has a packet to send.
	pub fn next_wake(&self) -> Option<Millis> {
		self.schedule.next_due()
	}

	/// Takes one game packet from the client.
	pub fn handle_packet(&mut self, now: Millis, env: &mut ServerEnv, type_id: u16, body: &[u8]) {
		let packet = Packet::decode(Direction::ClientToServer, type_id, body);
		if packet.status() == DecodeStatus::Failed {
			self.events
				.push_back(ServerEventKind::DecodeError { type_id });
			return;
		}
		if !handled_by_server(type_id) {
			self.unexpected(type_id, "no server handler for this type");
			return;
		}
		if self.phase == ServerPhase::AwaitingLogin {
			self.handle_before_login(now, env, type_id, &packet);
		} else if self.phase == ServerPhase::Refused {
			self.unexpected(type_id, "after the login was refused");
		} else {
			self.dispatch(now, env, type_id, body, &packet);
		}
	}

	/// Runs the timers: sends the periodic packets that are due.
	pub fn tick(&mut self, now: Millis, env: &mut ServerEnv) {
		for due in self.schedule.take_due(now) {
			self.send_periodic(now, env, due);
		}
	}

	/// The client is gone: its user can log in again.
	pub fn on_left(&mut self, env: &mut ServerEnv) {
		if let Some(user) = self.user.take() {
			env.accounts.release(&user);
		}
	}

	// ---- shared by the script files

	fn handle_before_login(
		&mut self,
		now: Millis,
		env: &mut ServerEnv,
		type_id: u16,
		packet: &Packet,
	) {
		match packet {
			Packet::Decoded {
				message: Message::Login(login),
				..
			} => self.on_login(now, env, login),
			_ => self.unexpected(type_id, "before the login"),
		}
	}

	fn set_phase(&mut self, phase: ServerPhase) {
		if self.phase != phase {
			self.phase = phase;
			self.events.push_back(ServerEventKind::PhaseChanged(phase));
		}
	}

	fn unexpected(&mut self, type_id: u16, why: &'static str) {
		self.events
			.push_back(ServerEventKind::Unexpected { type_id, why });
	}

	fn unanswered(&mut self, type_id: u16) {
		self.events
			.push_back(ServerEventKind::Unanswered { type_id });
	}

	fn send_message(&mut self, type_id: u16, message: &Message) {
		let mut writer = Writer::new();
		message.write(&mut writer);
		if let Ok(body) = writer.finish() {
			self.send_body(type_id, body);
		}
	}

	fn send_body(&mut self, type_id: u16, body: Vec<u8>) {
		let delivery = delivery_for(type_id);
		self.outgoing.push_back(Outgoing {
			type_id,
			body,
			delivery,
		});
	}
}

/// Types the stock client sends although the packet table does not list the server as their handler: the game-entity
/// message (301), seen three times client to server in cap12 and in the stub run of harness `net_stub_client`.
const SENT_BY_CLIENT_DESPITE_TABLE: [u16; 1] = [301];

/// True when the server handles this type: the packet table says so, or the stock client is known to send it.
fn handled_by_server(type_id: u16) -> bool {
	SENT_BY_CLIENT_DESPITE_TABLE.contains(&type_id)
		|| packet_info(type_id).is_some_and(|info| info.handled_by.contains('S'))
}
