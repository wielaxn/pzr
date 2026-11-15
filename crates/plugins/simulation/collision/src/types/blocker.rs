//! What stopped a step.

/// What stopped a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocker {
	/// A low fence, a low wall or a gate on the edge: a character that runs at it vaults over (player-traversal TF7), and a walking one stops.
	LowFence,
	/// A wall piece, a fence, a see-through wall on the edge.
	Wall,
	/// A window, open or shut: the walking player does not pass it.
	Window,
	/// A door that is shut.
	ClosedDoor,
	/// The square cannot be entered: it is not loaded, or holds something solid or furniture that fills it.
	Square,
}
