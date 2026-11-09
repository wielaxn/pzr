//! The client options about the window and the frame rate.

use pz_data_options::ClientOptions;

use crate::logic::value_reader::{flag, text, whole};

/// The window and frame options of `options.ini`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphicsOptions {
	/// `vsync`: wait for the display's refresh.
	pub vsync: bool,
	/// `fullScreen`: the window covers the display.
	pub full_screen: bool,
	/// `borderless`: the window has no frame.
	pub borderless: bool,
	/// `lockCursorToWindow`: the mouse cannot leave the window.
	pub lock_cursor_to_window: bool,
	/// `uncappedFPS`: no frame-rate cap (a read turns it off, spec I4).
	pub uncapped_fps: bool,
	/// `frameRate`: the cap, 24 to 244.
	pub frame_rate: u32,
	/// `width`: the window width in pixels.
	pub width: u32,
	/// `height`: the window height in pixels.
	pub height: u32,
	/// `screenFilter`: `nearest` or `linear`.
	pub screen_filter: String,
	/// `focusloss`: held as the stock names it; no engine rule reads it yet.
	pub pause_on_focus_loss: bool,
}

impl GraphicsOptions {
	/// The group read from the current values of the client options.
	pub fn from_options(options: &ClientOptions) -> GraphicsOptions {
		let pixels = |name: &str| u32::try_from(whole(options, name)).unwrap_or(0);
		GraphicsOptions {
			vsync: flag(options, "vsync"),
			full_screen: flag(options, "fullScreen"),
			borderless: flag(options, "borderless"),
			lock_cursor_to_window: flag(options, "lockCursorToWindow"),
			uncapped_fps: flag(options, "uncappedFPS"),
			frame_rate: pixels("frameRate"),
			width: pixels("width"),
			height: pixels("height"),
			screen_filter: text(options, "screenFilter"),
			pause_on_focus_loss: flag(options, "focusloss"),
		}
	}
}

impl Default for GraphicsOptions {
	/// The stock's defaults.
	fn default() -> GraphicsOptions {
		GraphicsOptions::from_options(&ClientOptions::new())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_defaults_are_the_stock_tables() {
		let stock = GraphicsOptions::default();
		assert_eq!((stock.frame_rate, stock.width, stock.height), (60, 1280, 720));
		assert_eq!(stock.screen_filter, "nearest");
		assert!(
			!stock.vsync && !stock.full_screen && stock.pause_on_focus_loss && !stock.uncapped_fps
		);
	}

	#[test]
	fn a_file_that_asks_for_uncapped_frames_gets_the_capped_rate() {
		let mut options = ClientOptions::new();
		assert!(options.read_ini_text("version=8\nuncappedFPS=true\nframeRate=144\n", "en"));
		let group = GraphicsOptions::from_options(&options);
		assert!(!group.uncapped_fps);
		assert_eq!(group.frame_rate, 60);
	}
}
