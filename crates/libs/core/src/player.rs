//! Which local player a per-player thing belongs to.
//!
//! The original keeps one set of vision flags, cut-away flags and the like per local player (up to four on one machine), and
//! the Lua calls take a player index. Every per-player value in the engine takes a [`LocalPlayerId`] so that split screen needs
//! no redesign (`docs/plans/extensions.md`, "Local splitscreen"). The single player is `LocalPlayerId(0)`.

/// The index of a local player on this machine: 0 for the first, up to [`MAX_LOCAL_PLAYERS`] minus one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LocalPlayerId(pub u8);

/// How many local players one machine holds (the original's four split-screen slots; seen bits are kept per slot).
pub const MAX_LOCAL_PLAYERS: u8 = 4;

impl LocalPlayerId {
	/// The only player of a one-player game.
	pub const FIRST: LocalPlayerId = LocalPlayerId(0);

	/// The player index as the Lua calls spell it (`isCanSee(playerIndex)`).
	pub const fn index(self) -> usize {
		self.0 as usize
	}
}
