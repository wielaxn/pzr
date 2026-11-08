//! What an object is doing: a door open or shut, locked, barricaded; a window open, smashed, locked, barricaded; a curtain drawn; a
//! light switch on (spec `spec/sim/doors-windows.md`).
//!
//! The state of an object the game has not touched comes from its map tile ([`ObjectState::initial_of`]). The state of an object that
//! has been promoted to an entity (`crate::edit::WorldEditor::promote`) is kept by its chunk and read back through
//! `WorldView::object_state`, so every reader sees an edit with the chunk's revision (`docs/design/world.md` deviation 20).

mod barricade;
mod change;
mod door;
mod initial;
mod window;

pub use barricade::{Barricade, MAX_PLANKS, metal_health, plank_health};
pub use change::{ChangeRefused, StateChange};
pub use door::{DoorLock, DoorState};
pub use initial::barricade_is_allowed;
pub use window::WindowState;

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
