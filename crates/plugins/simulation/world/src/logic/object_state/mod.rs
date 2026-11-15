//! What an object is doing: a door open or shut, locked, barricaded; a window open, smashed, locked, barricaded; a curtain drawn; a
//! light switch on (spec `spec/sim/doors-windows.md`).
//!
//! The state of an object the game has not touched comes from its map tile ([`ObjectState::initial_of`]). The state of an object that
//! has been promoted to an entity (`crate::edit::WorldEditor::promote`) is kept by its chunk and read back through
//! `WorldView::object_state`, so every reader sees an edit with the chunk's revision (`docs/design/world.md` deviation 20).

mod barricade;
mod change;
mod door;
mod door_edits;
mod door_site;
#[cfg(test)]
mod door_site_tests;
mod door_toggle;
mod initial;
mod window;
mod window_edits;
mod window_site;
mod window_toggle;

pub use barricade::{Barricade, MAX_PLANKS, metal_health, plank_health};
pub use change::{ChangeRefused, StateChange};
pub use door::{DoorLock, DoorState, NO_KEY_NUMBER};
pub use door_edits::{flip_one_leaf_edits, toggle_edits};
pub use door_site::{
	DoorFound, DoorSite, DoorSprite, Toggler, door_at, door_on_edge, door_sprite, is_obstructed,
	other_leaves, other_picture, toggle_facts,
};
pub use door_toggle::{
	DoorSound, DoorToggle, DoorToggleFacts, DoorWarning, GarageSide, ThumpableToggleFacts,
	toggle_door, toggle_thumpable_door,
};
pub use initial::barricade_is_allowed;
pub use window::WindowState;
pub use window_edits::{set_window_state_edit, toggle_window_edits};
pub use window_site::{
	WindowFound, WindowSite, WindowSprite, picture_after_flip, window_at, window_on_edge,
	window_sprite,
};
pub use window_toggle::{WindowToggle, WindowToggleFacts, toggle_window};

/// What an object is doing, for the rules that need it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectState {
	Plain,
	Door(DoorState),
	Window(WindowState),
	/// A curtain drawn shut (`open: false`) or open (spec W5).
	Curtain {
		open: bool,
	},
	LightSwitch {
		on: bool,
	},
}

impl ObjectState {
	/// The barricade on a door or window, if it has one.
	pub fn barricade(&self) -> Option<&Barricade> {
		match self {
			ObjectState::Door(door) => door.barricade.as_ref(),
			ObjectState::Window(window) => window.barricade.as_ref(),
			_ => None,
		}
	}
}
