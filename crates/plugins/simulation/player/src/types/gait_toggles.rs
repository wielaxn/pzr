//! What the stock's control options say about the gait keys.

use pz_options::ControlOptions;

/// What the stock's options (`toggleToRun`, `toggleToSprint`, `dblTapJogToSprint` of `options.ini`) decide about the gait keys (PL-I4): whether one press of the sprint key (or the run key) switches the gait on until
/// the player stops moving, or the key must be held; and whether two quick presses of the run key start a sprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GaitToggles {
	/// A press of the sprint key switches the sprint on until the player stops (the stock's `toggleToSprint`, on).
	pub toggle_to_sprint: bool,
	/// A press of the run key switches the run on until the player stops (the stock's `toggleToRun`, off: the run is a hold).
	pub toggle_to_run: bool,
	/// A second press of the run key within a short time of the first starts a sprint that lasts while the run key is held (the stock's
	/// `dblTapJogToSprint`, off).
	pub double_tap_to_sprint: bool,
}

impl GaitToggles {
	/// The toggles the client options say.
	pub fn from_options(options: &ControlOptions) -> GaitToggles {
		GaitToggles {
			toggle_to_sprint: options.toggle_to_sprint,
			toggle_to_run: options.toggle_to_run,
			double_tap_to_sprint: options.double_tap_jog_to_sprint,
		}
	}

	/// The stock's options (spec player-locomotion PL-I4; `spec/data/client-options.tsv`): sprint toggles, run is a hold, no double tap.
	pub const STOCK: GaitToggles = GaitToggles {
		toggle_to_sprint: true,
		toggle_to_run: false,
		double_tap_to_sprint: false,
	};
}

impl Default for GaitToggles {
	/// The stock's options.
	fn default() -> GaitToggles {
		GaitToggles::STOCK
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_stock_defaults_of_the_options_are_the_stock_toggles() {
		assert_eq!(GaitToggles::from_options(&ControlOptions::default()), GaitToggles::STOCK);
	}

	#[test]
	fn each_toggle_follows_its_option() {
		let options = ControlOptions {
			toggle_to_run: true,
			toggle_to_sprint: false,
			double_tap_jog_to_sprint: true,
			..ControlOptions::default()
		};
		let toggles = GaitToggles::from_options(&options);
		assert!(toggles.toggle_to_run && !toggles.toggle_to_sprint && toggles.double_tap_to_sprint);
	}
}
