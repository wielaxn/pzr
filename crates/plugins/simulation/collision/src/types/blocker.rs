//! What stopped a step.

/// What stopped a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocker {
	/// A wall piece, a fence, a see-through wall on the edge.
	Wall,
	/// A window, open or shut: the walking player does not pass it.
	Window,
	/// A door that is shut.
	ClosedDoor,
	/// The square cannot be entered: it is not loaded, or holds something solid or furniture that fills it.
	Square,
}
