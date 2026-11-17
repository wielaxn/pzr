//! What the interact key's decision found to do (spec player-interaction PI4).

use pz_world::SquarePos;

/// What the key asks of a window (spec player-interaction PI5, world-interaction WI2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowContext {
	/// A tap or a hold at a shut window: the window is opened.
	Open,
	/// A tap at an open window: the window is shut.
	Close,
	/// A hold at an open or broken window, or a tap at one with its glass out: the player climbs through.
	ClimbThrough,
}

impl WindowContext {
	/// The name of the contextual action the host hands to the Lua hook (`Hook.ContextualAction`).
	pub fn action_name(self) -> &'static str {
		match self {
			WindowContext::Open => "OpenWindow",
			WindowContext::Close => "CloseWindow",
			WindowContext::ClimbThrough => "ClimbThroughWindow",
		}
	}
}

/// A thing the key does. Only the results that are built are here; the curtain, seat and hop results join them as their tasks are built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractResult {
	/// Toggle the door at this place of a square's list.
	ToggleDoor {
		square: SquarePos,
		index: usize,
	},
	/// Open, shut or climb through the window at this place of a square's list.
	Window {
		context: WindowContext,
		square: SquarePos,
		index: usize,
	},
}

impl InteractResult {
	/// PI4: the priority of the result; the highest wins.
	pub fn priority(&self) -> u32 {
		match self {
			InteractResult::ToggleDoor {
				..
			}
			| InteractResult::Window {
				..
			} => DOOR_PRIORITY,
		}
	}
}

/// PI4: a door, a window and a ladder are all at priority 100.
const DOOR_PRIORITY: u32 = 100;

/// A result and where it was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
	pub result: InteractResult,
	/// Found on a side behind the player (PI3).
	pub behind: bool,
}
