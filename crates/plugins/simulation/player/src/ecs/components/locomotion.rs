//! The player's state of movement between ticks.

use crate::logic::gait::{Gait, ToggleState};
use crate::logic::startup::Motion;
use crate::logic::strafe_ramp::StrafeRamp;
use crate::types::{HeldKeys, VaultTravel};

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
	/// gait the animation reads (a vault excepted: it keeps the gait it had), but they move nothing. Set and cleared by the animation plugin when the state changes.
	pub movement_ignored: bool,
	/// The character is knocked down, getting up or lying on the ground (player-traversal TV28c): the keys are not read at all, so the gait variables stay as
	/// they were when the state began, and the facing and the body angle do not turn; what the keys ask for is played once control returns. Set and cleared by
	/// the animation plugin with the state.
	pub lying_down: bool,
	/// The state that ignores the keys moves the character by the travel of its clips all the same (the get-up's scramble clips: player-traversal TV28). Set
	/// and cleared by the animation plugin with the state.
	pub clip_driven: bool,
	/// The character is vaulting a fence (player-traversal TV4, TV5): the clips' travel along the vault's axis moves it, through the fence's
	/// edge, and it faces the way it vaults. Set and cleared by the animation plugin with the climb state.
	pub vault: Option<VaultTravel>,
	/// The character is in a climb state (a fence, a window, a wall, a rope or a ladder): it does not fall (player-traversal TF1). Set and
	/// cleared by the animation plugin with the state.
	pub climbing: bool,
	/// The update-units (a thirtieth of a second each) left before a sprint into a wall can throw the player down again (player-collision PK8).
	pub wall_hit_units_left: f64,
	/// The keys held in the last update, also while a vault keeps the gait (player-traversal TV28).
	pub held: HeldKeys,
}
