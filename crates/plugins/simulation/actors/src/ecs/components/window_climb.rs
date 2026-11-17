//! The window a character was told to climb through (spec player-traversal TV10 to TV12, world-interaction WI16).

/// The window a character was told to climb through (`climbThroughWindow`). The Lua call sets it; the animation plugin starts the climb state, moves the
/// character through the window and takes the component away when the state is over. A character with none is climbing through no window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowClimb {
	/// The square that holds the window's edge, and the window's place in that square's list.
	pub square: [i32; 3],
	pub index: usize,
	/// The window is on the north edge of its square (else the west edge).
	pub north: bool,
	/// The state has been started: the event is reported and the character moves by the climb.
	pub started: bool,
	/// The machine has been seen in the state; the task ends when it leaves it again.
	pub entered: bool,
}

impl WindowClimb {
	/// A climb not started yet.
	pub fn new(
		square: [i32; 3],
		index: usize,
		north: bool,
	) -> WindowClimb {
		WindowClimb {
			square,
			index,
			north,
			started: false,
			entered: false,
		}
	}
}
