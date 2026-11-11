//! The client options about the aim marker: the ring on the ground and the firearm reticle (spec render.aimring.options.001).
//!
//! These are the stock's own options under the stock's own names; no setting of the engine repeats them (spec aim-ring AR21).

use pz_data_options::ClientOptions;

use crate::logic::value_reader::{flag, whole};

/// The aim marker options of `options.ini`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AimMarkerOptions {
	/// `iso_cursor`: how strongly the ring is drawn, 0 (off) to 6 (the alpha table of the marker); also the switch of the hidden mouse pointer.
	pub iso_cursor: u32,
	/// `showCursorWhileAiming`: the mouse's own pointer stays on the screen while the player aims.
	pub show_cursor_while_aiming: bool,
	/// `reticleMode`: 0 spreads the arcs by the hit chance, 1 by the aim penalty.
	pub reticle_mode: u32,
	/// `showAimTexture`: the filled aim disc is drawn at the centre.
	pub show_aim_texture: bool,
	/// `aimTextureIndex`: which aim disc picture (0 to 17).
	pub aim_texture_index: u32,
	/// `showReticleTexture`: the centre circle is drawn.
	pub show_reticle_texture: bool,
	/// `reticleTextureIndex`: which centre circle picture (0 to 6).
	pub reticle_texture_index: u32,
	/// `showValidTargetReticleTexture`: the centre circle changes when the aim has a valid target.
	pub show_valid_target_reticle_texture: bool,
	/// `validTargetReticleTextureIndex`: which centre circle picture a valid target shows (0 to 6).
	pub valid_target_reticle_texture_index: u32,
	/// `crosshairTextureIndex`: which of the three sets of arcs (0 to 2).
	pub crosshair_texture_index: u32,
	/// `maxCrosshairOffset`: the widest the arcs spread, in percent of the window's width (stored range 0 to 11; a setter value outside it is refused, so the option screen's 100 to 20 percent change nothing, Q311: the option table's range does the refusing).
	pub max_crosshair_offset: u32,
	/// `reticleCameraZoom`: the reticle's tiles grow and shrink with the picture of the world.
	pub reticle_camera_zoom: bool,
}

impl AimMarkerOptions {
	/// The group read from the current values of the client options.
	pub fn from_options(options: &ClientOptions) -> AimMarkerOptions {
		let count = |name: &str| u32::try_from(whole(options, name)).unwrap_or(0);
		AimMarkerOptions {
			iso_cursor: count("iso_cursor"),
			show_cursor_while_aiming: flag(options, "showCursorWhileAiming"),
			reticle_mode: count("reticleMode"),
			show_aim_texture: flag(options, "showAimTexture"),
			aim_texture_index: count("aimTextureIndex"),
			show_reticle_texture: flag(options, "showReticleTexture"),
			reticle_texture_index: count("reticleTextureIndex"),
			show_valid_target_reticle_texture: flag(options, "showValidTargetReticleTexture"),
			valid_target_reticle_texture_index: count("validTargetReticleTextureIndex"),
			crosshair_texture_index: count("crosshairTextureIndex"),
			max_crosshair_offset: count("maxCrosshairOffset"),
			reticle_camera_zoom: flag(options, "reticleCameraZoom"),
		}
	}
}

impl Default for AimMarkerOptions {
	/// The stock's defaults (spec aim-ring AR19).
	fn default() -> AimMarkerOptions {
		AimMarkerOptions::from_options(&ClientOptions::new())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_defaults_are_the_stock_tables() {
		let stock = AimMarkerOptions::default();
		assert_eq!(stock.iso_cursor, 5);
		assert!(!stock.show_cursor_while_aiming);
		assert_eq!(
			(stock.reticle_mode, stock.show_aim_texture, stock.aim_texture_index),
			(0, false, 0)
		);
		assert_eq!((stock.show_reticle_texture, stock.reticle_texture_index), (true, 0));
		assert_eq!(
			(stock.show_valid_target_reticle_texture, stock.valid_target_reticle_texture_index),
			(true, 3)
		);
		assert_eq!((stock.crosshair_texture_index, stock.max_crosshair_offset), (0, 5));
		assert!(!stock.reticle_camera_zoom);
	}

	#[test]
	fn the_crosshair_offset_refuses_the_menus_large_values_and_keeps_the_old_one() {
		use crate::ecs::resources::client_options_store::ClientOptionsStore;
		let mut store = ClientOptionsStore::defaults();
		for refused in ["100", "50", "20"] {
			assert!(store.set("maxCrosshairOffset", refused).is_err(), "{refused}");
			assert_eq!(AimMarkerOptions::from_options(store.options()).max_crosshair_offset, 5);
		}
		for (accepted, read_back) in [("11", 11), ("10", 10), ("5", 5), ("0", 0)] {
			store.set("maxCrosshairOffset", accepted).expect("inside the stored range");
			assert_eq!(
				AimMarkerOptions::from_options(store.options()).max_crosshair_offset,
				read_back
			);
		}
	}

	#[test]
	fn a_file_changes_the_group() {
		let mut options = ClientOptions::new();
		assert!(options.set_text("iso_cursor", "2"));
		assert!(options.set_text("showCursorWhileAiming", "true"));
		let group = AimMarkerOptions::from_options(&options);
		assert_eq!(group.iso_cursor, 2);
		assert!(group.show_cursor_while_aiming);
	}
}
