//! The client options about the light: how often the lighting engine renews it (spec lighting-grid LG10) and how dark the vision polygon is (VD7).
//!
//! These are the stock's own options under the stock's own names; no setting of the engine repeats them.

use pz_data_options::ClientOptions;

use crate::logic::value_reader::whole;

/// The lighting options of `options.ini`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightingOptions {
	/// `lightFPS`: how many times a second the lighting engine renews the light, 5 to 60 in the file (the engine itself clamps it to 1 to 120).
	pub light_fps: u32,
	/// `viewConeOpacity`: how dark the vision polygon's shadow is, 0 to 5 in the file, 3 by default.
	pub view_cone_opacity: u32,
}

impl LightingOptions {
	/// The group read from the current values of the client options.
	pub fn from_options(options: &ClientOptions) -> LightingOptions {
		LightingOptions {
			light_fps: u32::try_from(whole(options, "lightFPS")).unwrap_or(0),
			view_cone_opacity: u32::try_from(whole(options, "viewConeOpacity")).unwrap_or(0),
		}
	}
}

impl Default for LightingOptions {
	/// The stock's defaults.
	fn default() -> LightingOptions {
		LightingOptions::from_options(&ClientOptions::new())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_default_is_the_stocks_15_a_second() {
		assert_eq!(LightingOptions::default().light_fps, 15);
	}

	#[test]
	fn a_file_sets_the_rate() {
		let mut options = ClientOptions::new();
		assert!(options.read_ini_text("version=8\nlightFPS=60\n", "en"));
		assert_eq!(LightingOptions::from_options(&options).light_fps, 60);
	}

	#[test]
	fn a_rate_outside_the_files_range_keeps_the_default() {
		let mut options = ClientOptions::new();
		assert!(options.read_ini_text("version=8\nlightFPS=3\n", "en"));
		assert_eq!(
			LightingOptions::from_options(&options).light_fps,
			15,
			"the stock refuses a value below 5"
		);
	}

	#[test]
	fn the_polygon_is_three_steps_dark_by_default_and_a_file_sets_it() {
		assert_eq!(LightingOptions::default().view_cone_opacity, 3);
		let mut options = ClientOptions::new();
		assert!(options.read_ini_text("version=8\nviewConeOpacity=5\n", "en"));
		assert_eq!(LightingOptions::from_options(&options).view_cone_opacity, 5);
	}
}
