//! What stopped a step.

/// What stopped a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocker {
	/// A low fence, a low wall or a gate on the edge: a character that runs at it vaults over (player-traversal TF7), and a walking one stops.
	LowFence,
	/// A wall piece or a tall wooden fence on the edge: a sprinter that runs into it is thrown down (player-collision PK8).
	Wall,
	/// A tall see-through fence (chain link) that cannot be vaulted on the edge: it stops the player, and a sprinter that runs into it is not thrown down.
	TallFence,
	/// A window, open or shut: the walking player does not pass it.
	Window,
	/// A door that is shut.
	ClosedDoor,
	/// The square cannot be entered: it is not loaded, or holds something solid or furniture that fills it.
	Square,
}
