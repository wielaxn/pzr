//! The player's state of movement between ticks.

use crate::logic::gait::{Gait, ToggleState};
use crate::logic::startup::Motion;
use crate::logic::strafe_ramp::StrafeRamp;

/// The player's state of movement between ticks.
#[derive(Debug, Clone, Copy, Default)]
pub struct Locomotion {
	/// Sneaking is a flag that persists through standing, walking and running (PL-I3).
	pub sneaking: bool,
	/// The sprint and run toggles and the keys as they were at the last tick (PL-I4).
	pub toggles: ToggleState,
	/// The gait of the last tick; `None` when the player stands.
	pub gait: Option<Gait>,
	/// How fast the player moves now, and how long its gait has gone (client-rates G4).
	pub motion: Motion,
	/// How fast an aiming player moves when the animation plugin does not play the strafe clips for it.
	pub strafe_ramp: StrafeRamp,
	/// Either hand holds an item that forbids sprinting (the umbrellas). Set by the inventory when it exists.
	pub hand_item_forbids_sprint: bool,
	/// The action state the character is in ignores movement (player-states PS15, player-traversal TV5, TV16): the gait keys still give the
	/// gait the animation reads, but they move nothing. Set and cleared by the animation plugin when the state changes.
	pub movement_ignored: bool,
}
