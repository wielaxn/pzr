//! Which kind of host a session runs for.

use pz_time::SimMode;

/// What the session stands in for. It decides the update rate and which Lua events the host's VM is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionRole {
	/// One process with the interface and the world: the client of a single-player game, stepped by the frames of its window.
	SinglePlayer,
	/// A dedicated server: the world without a window, stepped by its own loop (the server's assembly still builds its own app: a later task).
	DedicatedServer,
}

impl SessionRole {
	/// The loop the world stands for, which decides the tick rate and how the update's multiplier is worked out.
	pub fn mode(self) -> SimMode {
		match self {
			SessionRole::SinglePlayer => SimMode::Solo,
			SessionRole::DedicatedServer => SimMode::Server,
		}
	}
}
