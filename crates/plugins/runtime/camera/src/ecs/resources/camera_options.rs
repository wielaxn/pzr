//! The camera's options (the stock options file's keys, spec Inventory of `spec/render/camera.md`).

use pz_options::{ControlOptions, ZoomOptions};

/// The options that decide how the camera behaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraOptions {
	/// `panCameraWhileAiming`: the aim pan (P8). On by default.
	pub pan_while_aiming: bool,
	/// `panCameraWhileDriving`: the vehicle pan (P7). Off by default.
	pub pan_while_driving: bool,
	/// `zoom`: the zoom switch (Z6). On by default.
	pub zoom_enabled: bool,
	/// `autozoom` of the first player (Z4). Off by default.
	pub auto_zoom: bool,
	/// `zoomLevels2x` (Z1): the text of the list. A profile without the key has all ten levels, which is the empty text.
	pub zoom_levels_text: String,
}

impl CameraOptions {
	/// The camera's options as the stock's client options say (`options.ini`): `zoom`, `zoomLevels2x`, the first player's `autozoom`,
	/// `panCameraWhileAiming` and `panCameraWhileDriving`. These are the stock's, not the engine's; the camera reads them from here.
	pub fn from_stock_options(
		zoom: &ZoomOptions,
		controls: &ControlOptions,
	) -> CameraOptions {
		CameraOptions {
			pan_while_aiming: controls.pan_camera_while_aiming,
			pan_while_driving: controls.pan_camera_while_driving,
			zoom_enabled: zoom.zoom_enabled,
			auto_zoom: zoom.auto_zoom[0],
			zoom_levels_text: zoom.zoom_levels_text(),
		}
	}
}

impl Default for CameraOptions {
	fn default() -> CameraOptions {
		CameraOptions {
			pan_while_aiming: true,
			pan_while_driving: false,
			zoom_enabled: true,
			auto_zoom: false,
			zoom_levels_text: String::new(),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_stock_defaults_are_the_cameras_defaults() {
		let from_stock =
			CameraOptions::from_stock_options(&ZoomOptions::default(), &ControlOptions::default());
		assert_eq!(from_stock, CameraOptions::default());
	}

	#[test]
	fn the_options_file_decides_the_zoom_and_the_aim_pan() {
		let zoom = ZoomOptions {
			zoom_enabled: false,
			zoom_levels: vec![50, 75],
			auto_zoom: [true, false, false, false],
		};
		let controls = ControlOptions {
			pan_camera_while_aiming: false,
			..ControlOptions::default()
		};
		let options = CameraOptions::from_stock_options(&zoom, &controls);
		assert!(!options.zoom_enabled && options.auto_zoom && !options.pan_while_aiming);
		assert_eq!(options.zoom_levels_text, "50;75");
	}
}
