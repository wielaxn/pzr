//! What the client does besides showing the world.

use std::net::SocketAddrV4;

/// The ways to run the client.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Mode {
	/// The free camera over the scene file's world; no simulation, no player.
	#[default]
	Viewer,
	/// A world of its own in this process, with the player's character; the camera follows it.
	SinglePlayer,
	/// A session with a server: the camera follows the player the server holds.
	Connect(SocketAddrV4),
	/// A dev mode: the window shows the main menu the shipped interface Lua builds, and no game runs (interface step U2; not the game's start).
	Menu,
}

/// The server named by `--connect HOST:PORT` (an IPv4 address and a port).
pub fn parse_address(text: &str) -> Result<SocketAddrV4, String> {
	text.parse().map_err(|_| format!("--connect needs IPV4:PORT, not {text:?}"))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn an_address_has_a_port() {
		assert!(parse_address("127.0.0.1:16261").is_ok());
		assert!(parse_address("127.0.0.1").is_err());
		assert!(parse_address("not an address").is_err());
	}
}
