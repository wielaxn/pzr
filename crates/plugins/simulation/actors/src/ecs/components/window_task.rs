//! The window a character is opening or closing (spec world-interaction WI12).

/// Which way the sash goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowTaskKind {
	Open,
	Close,
}

/// The window a character was told to open or close (`openWindow`, `closeWindow`). The Lua call sets it; the animation plugin starts the state, plays it
/// and takes the component away when the state is over. A character with none is working at no window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowTask {
	pub kind: WindowTaskKind,
	/// The square that holds the window's edge, and the window's place in that square's list.
	pub square: [i32; 3],
	pub index: usize,
	/// The window is on the north edge of its square (else the west edge).
	pub north: bool,
	/// The state has been started: the variables are set and the event is reported.
	pub started: bool,
	/// The machine has been seen in the state; the task ends when it leaves it again.
	pub entered: bool,
}

impl WindowTask {
	/// A task not started yet.
	pub fn new(
		kind: WindowTaskKind,
		square: [i32; 3],
		index: usize,
		north: bool,
	) -> WindowTask {
		WindowTask {
			kind,
			square,
			index,
			north,
			started: false,
			entered: false,
		}
	}
}
