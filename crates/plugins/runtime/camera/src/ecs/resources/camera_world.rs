//! The game around the camera.

use crate::logic::pan_joypad::JoypadPanFacts;

/// The game around the camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraWorld {
	/// The game speed is 0: no update runs, the camera still draws (O3).
	pub game_paused: bool,
	/// The mouse is over the inventory window (P1).
	pub mouse_over_inventory: bool,
	/// A text box is being edited: the zoom keys do nothing (Z7).
	pub text_entry: bool,
	/// The joypad bound to the player, if any (P6).
	pub joypad: Option<JoypadPanFacts>,
	/// How many local players share the window (V2).
	pub player_count: usize,
	/// This camera's player (0 to 3).
	pub player_index: usize,
}

impl Default for CameraWorld {
	fn default() -> CameraWorld {
		CameraWorld {
			game_paused: false,
			mouse_over_inventory: false,
			text_entry: false,
			joypad: None,
			player_count: 1,
			player_index: 0,
		}
	}
}
