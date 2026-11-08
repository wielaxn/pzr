//! The server's own settings: who it says it is and which login rules it applies.

use std::net::{Ipv4Addr, SocketAddrV4};

use crate::logic::client_session::config::CLIENT_VERSION;
use crate::logic::transport::Settings;

/// Players the stock server allowed in capture cap12 (spec login-handshake L4.7).
pub const DEFAULT_MAX_PLAYERS: usize = 32;
/// Default game port of the stock server (spec raknet-transport, "Behaviour").
pub const DEFAULT_PORT: u16 = 16261;

/// What the server does with a chunk request it has no chunk for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingChunk {
	/// Answer "not required": the client is told it already has the chunk (spec packets-first-set P3.1, source only).
	NotRequired,
	/// Answer with the content's stand-in chunk, so the client gets something to load.
	StandIn,
	/// Send nothing; the client asks again after its own timeout.
	Ignore,
}

/// Settings of a [`crate::server::Server`].
#[derive(Debug, Clone)]
pub struct ServerOptions {
	/// The address clients dial; it is listed in the connected handshake (spec raknet-transport T4.2).
	pub address: SocketAddrV4,
	/// A 64-bit value that names this server in the offline handshake (spec T2.2: any value works).
	pub guid: u64,
	/// The version string a client must send, compared for equality after trimming (spec L2.3).
	pub version: String,
	/// A new account is made on first login (the server option `Open`, spec L10, L12).
	pub open: bool,
	/// Players at once; one more is refused with `ServerFull` (spec L12).
	pub max_players: usize,
	/// Accept user names with characters outside ASCII (the server option `AllowNonAsciiUsername`).
	pub allow_non_ascii_names: bool,
	/// Chunk requests the content cannot answer.
	pub missing_chunk: MissingChunk,
	/// Transport timers; the server's measured values (spec checksum-and-loss L1, L2).
	pub transport: Settings,
}

impl ServerOptions {
	/// The stock server's defaults, listening on `address`.
	pub fn new(
		address: SocketAddrV4,
		guid: u64,
	) -> Self {
		Self {
			address,
			guid,
			version: CLIENT_VERSION.to_owned(),
			open: true,
			max_players: DEFAULT_MAX_PLAYERS,
			allow_non_ascii_names: false,
			missing_chunk: MissingChunk::StandIn,
			transport: Settings::server(),
		}
	}
}

impl Default for ServerOptions {
	fn default() -> Self {
		Self::new(SocketAddrV4::new(Ipv4Addr::LOCALHOST, DEFAULT_PORT), 1)
	}
}
