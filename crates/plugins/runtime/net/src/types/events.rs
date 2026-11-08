//! What the server tells its owner, as a typed stream, and the counters behind it.

use std::collections::BTreeMap;
use std::net::SocketAddrV4;

/// Where one client stands in the login script (spec login-handshake L1). The order is the order of the script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ServerPhase {
	/// Connected at the transport level; no login yet.
	AwaitingLogin,
	/// Logged in; the connection details are sent.
	LoggedIn,
	/// The login queue let the client in: data requests, checksums and chunk requests are valid now (spec L6).
	Admitted,
	/// The player is created.
	Created,
	/// The player connected: the world state is sent and the periodic packets run (spec L11).
	InWorld,
	/// The login was refused.
	Refused,
}

/// Why a client is no longer connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftReason {
	/// The client sent a disconnect notification.
	Disconnected,
	/// The client went silent for the timeout.
	TimedOut,
	/// The server told the client to go (a refusal).
	Removed,
}

/// Something that happened to one client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerEventKind {
	/// The connected handshake finished.
	Connected,
	/// The login was accepted.
	LoginAccepted {
		/// The trimmed user name.
		user: String,
	},
	/// The login was refused.
	LoginDenied {
		/// The user name as sent.
		user: String,
		/// The reason string sent to the client (spec L12).
		reason: String,
	},
	/// The client moved to another phase of the script.
	PhaseChanged(ServerPhase),
	/// The client's player is in the world.
	EnteredWorld {
		/// The user name.
		user: String,
	},
	/// A packet the server knows but has no content to answer. These are the next work items of the stub.
	Unanswered {
		/// Packet type id.
		type_id: u16,
	},
	/// A packet that does not fit its layout.
	DecodeError {
		/// Packet type id.
		type_id: u16,
	},
	/// A packet the script does not expect at this point, or a type the server does not handle.
	Unexpected {
		/// Packet type id.
		type_id: u16,
		/// Why it is unexpected, in plain words.
		why: &'static str,
	},
	/// The client is gone.
	Left(LeftReason),
}

/// An event with the client it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerEvent {
	/// The client's address.
	pub client: SocketAddrV4,
	/// What happened.
	pub kind: ServerEventKind,
}

/// Counters over everything the server has seen, for the harness.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ServerStats {
	/// Clients that finished the connected handshake.
	pub connections: u64,
	/// Logins accepted.
	pub logins_accepted: u64,
	/// Logins refused.
	pub logins_denied: u64,
	/// Players that entered the world.
	pub entered_world: u64,
	/// Client packets received, by type id.
	pub received: BTreeMap<u16, u64>,
	/// Server packets sent, by type id.
	pub sent: BTreeMap<u16, u64>,
	/// Client packets the server knows and cannot answer yet, by type id.
	pub unanswered: BTreeMap<u16, u64>,
	/// Client packets the script does not expect, by type id.
	pub unexpected: BTreeMap<u16, u64>,
	/// Client packets whose body did not fit the layout.
	pub decode_errors: u64,
}

impl ServerStats {
	/// Total client packets that were unexpected.
	pub fn unexpected_total(&self) -> u64 {
		self.unexpected.values().sum()
	}

	/// Total client packets that were unanswered.
	pub fn unanswered_total(&self) -> u64 {
		self.unanswered.values().sum()
	}

	pub(crate) fn count(
		&mut self,
		kind: &ServerEventKind,
	) {
		match kind {
			ServerEventKind::Connected => self.connections += 1,
			ServerEventKind::LoginAccepted {
				..
			} => self.logins_accepted += 1,
			ServerEventKind::LoginDenied {
				..
			} => self.logins_denied += 1,
			ServerEventKind::EnteredWorld {
				..
			} => self.entered_world += 1,
			ServerEventKind::Unanswered {
				type_id,
			} => *self.unanswered.entry(*type_id).or_insert(0) += 1,
			ServerEventKind::Unexpected {
				type_id,
				..
			} => *self.unexpected.entry(*type_id).or_insert(0) += 1,
			ServerEventKind::DecodeError {
				..
			} => self.decode_errors += 1,
			ServerEventKind::PhaseChanged(_) | ServerEventKind::Left(_) => {}
		}
	}
}
