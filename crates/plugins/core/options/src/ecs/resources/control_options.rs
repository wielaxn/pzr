//! The client options about how the player controls the game.

use pz_data_options::ClientOptions;

use crate::logic::value_reader::flag;

/// The controls options of `options.ini`, by the stock's names. The stock's defaults are the table's (spec `spec/data/client-options.tsv`):
/// the sprint toggles, the run is a hold, there is no double tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlOptions {
	/// `toggleToAim`: a press of the aim input switches aiming on.
	pub toggle_to_aim: bool,
	/// `toggleToRun`: a press of the run key switches the run on until the player stops.
	pub toggle_to_run: bool,
	/// `toggleToSprint`: a press of the sprint key switches the sprint on until the player stops.
	pub toggle_to_sprint: bool,
	/// `dblTapJogToSprint`: a second press of the run key soon after the first starts a sprint.
	pub double_tap_jog_to_sprint: bool,
	/// `panCameraWhileAiming`: the view pans toward the mouse while aiming.
	pub pan_camera_while_aiming: bool,
	/// `panCameraWhileDriving`: the view pans toward the mouse while driving.
	pub pan_camera_while_driving: bool,
	/// `radialMenuKeyToggle`: held as the stock names it; the radial menu is a Lua screen.
	pub radial_menu_key_toggle: bool,
	/// `reloadRadialInstant`: held as the stock names it; the radial menu is a Lua screen.
	pub reload_radial_instant: bool,
	/// `autoProneAtk`: held as the stock names it; no engine rule reads it yet.
	pub auto_prone_attack: bool,
}

impl ControlOptions {
	/// The group read from the current values of the client options.
	pub fn from_options(options: &ClientOptions) -> ControlOptions {
		ControlOptions {
			toggle_to_aim: flag(options, "toggleToAim"),
			toggle_to_run: flag(options, "toggleToRun"),
			toggle_to_sprint: flag(options, "toggleToSprint"),
			double_tap_jog_to_sprint: flag(options, "dblTapJogToSprint"),
			pan_camera_while_aiming: flag(options, "panCameraWhileAiming"),
			pan_camera_while_driving: flag(options, "panCameraWhileDriving"),
			radial_menu_key_toggle: flag(options, "radialMenuKeyToggle"),
			reload_radial_instant: flag(options, "reloadRadialInstant"),
			auto_prone_attack: flag(options, "autoProneAtk"),
		}
	}
}

impl Default for ControlOptions {
	/// The stock's defaults.
	fn default() -> ControlOptions {
		ControlOptions::from_options(&ClientOptions::new())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_defaults_are_the_stock_tables() {
		let stock = ControlOptions::default();
		assert!(
			stock.toggle_to_sprint
				&& stock.pan_camera_while_aiming
				&& stock.radial_menu_key_toggle
				&& stock.auto_prone_attack
		);
		assert!(!stock.toggle_to_run && !stock.double_tap_jog_to_sprint && !stock.toggle_to_aim);
		assert!(!stock.pan_camera_while_driving && !stock.reload_radial_instant);
	}

	#[test]
	fn the_group_follows_the_options() {
		let mut options = ClientOptions::new();
		options.set_text("toggleToRun", "true");
		options.set_text("dblTapJogToSprint", "1");
		options.set_text("toggleToSprint", "false");
		let group = ControlOptions::from_options(&options);
		assert!(group.toggle_to_run && group.double_tap_jog_to_sprint && !group.toggle_to_sprint);
	}
}
