//! The client options about the zoom.

use pz_data_options::ClientOptions;

use crate::logic::value_reader::{flag, flag_list, whole_list};

/// The zoom options of `options.ini`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoomOptions {
	/// `zoom`: the wheel zooms the view.
	pub zoom_enabled: bool,
	/// `zoomLevels2x`: the zoom levels as percentages; empty means the camera's own list.
	pub zoom_levels: Vec<u32>,
	/// `autozoom`: the camera picks the zoom, one flag for each of the four player slots.
	pub auto_zoom: [bool; 4],
}

impl ZoomOptions {
	/// The group read from the current values of the client options.
	pub fn from_options(options: &ClientOptions) -> ZoomOptions {
		let mut auto_zoom = [false; 4];
		for (slot, on) in flag_list(options, "autozoom").into_iter().take(4).enumerate() {
			auto_zoom[slot] = on;
		}
		ZoomOptions {
			zoom_enabled: flag(options, "zoom"),
			zoom_levels: whole_list(options, "zoomLevels2x"),
			auto_zoom,
		}
	}

	/// The zoom levels in the text form the camera's options take (`50;75;125`); empty for no list.
	pub fn zoom_levels_text(&self) -> String {
		self.zoom_levels.iter().map(u32::to_string).collect::<Vec<_>>().join(";")
	}
}

impl Default for ZoomOptions {
	/// The stock's defaults: the zoom on, no list (a fresh file writes 50 to 200, spec C6), the auto zoom off.
	fn default() -> ZoomOptions {
		ZoomOptions::from_options(&ClientOptions::new())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_defaults_are_the_stock_tables() {
		let stock = ZoomOptions::default();
		assert!(stock.zoom_enabled && stock.zoom_levels.is_empty());
		assert_eq!(stock.auto_zoom, [false; 4]);
		assert_eq!(stock.zoom_levels_text(), "");
	}

	#[test]
	fn the_levels_and_the_first_slot_follow_the_options() {
		let mut options = ClientOptions::new();
		options.set_text("zoomLevels2x", "50;75;125");
		options.set_text("autozoom", "true,false,false,false");
		let group = ZoomOptions::from_options(&options);
		assert_eq!(group.zoom_levels_text(), "50;75;125");
		assert!(group.auto_zoom[0]);
	}
}
