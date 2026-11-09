//! Everything the choice of the pan source looks at.

use crate::types::joypad_pan_facts::JoypadPanFacts;
use crate::types::vehicle_pan_facts::VehiclePanFacts;

/// P1: everything the choice looks at, for the camera of one local player.
#[derive(Debug, Clone, Copy, Default)]
pub struct PanFacts {
	/// The player is the first local player: the only one with the mouse.
	pub is_first_player: bool,
	/// The `panCameraWhileDriving` option.
	pub pan_while_driving: bool,
	/// The `panCameraWhileAiming` option.
	pub pan_while_aiming: bool,
	/// The vehicle the player sits in, if any.
	pub vehicle: Option<VehiclePanFacts>,
	/// The joypad bound to the player, if any (a joypad player never uses the mouse branches).
	pub joypad: Option<JoypadPanFacts>,
	/// The pan key is down and the player is not blocked from moving.
	pub pan_key_held: bool,
	pub movement_blocked: bool,
	/// The player is aiming (the aim input held, or an attack animation running).
	pub aiming: bool,
	pub game_paused: bool,
	pub dead: bool,
	pub mouse_over_inventory: bool,
}
