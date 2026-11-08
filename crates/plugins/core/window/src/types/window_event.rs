//! What happened to a window, as the world sees it.

use pz_entities::hecs::Entity;

/// One thing that happened to a window; `window` is its entity, or `None` for an event that is not a window's (the program being asked to quit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowEvent {
	/// The drawing area has a new size in pixels.
	Resized {
		window: Option<Entity>,
		width: u32,
		height: u32,
	},
	/// The user asked to close the window, or the program was asked to quit.
	CloseRequested {
		window: Option<Entity>,
	},
	/// The window's contents were uncovered or the window was shown again: what it holds has to be put on it once more.
	Exposed {
		window: Option<Entity>,
	},
	FocusGained {
		window: Option<Entity>,
	},
	FocusLost {
		window: Option<Entity>,
	},
}
