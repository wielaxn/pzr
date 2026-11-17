//! The configuration of one window, as plain data.

use crate::types::window_mode::WindowMode;
use crate::types::window_resolution::WindowResolution;

/// What a window should be like. A system brings the real window in line when this changes; events from the real window (a resize, a
/// focus change) write back into it.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
	pub title: String,
	pub resolution: WindowResolution,
	/// Where the window's corner is; `None` lets the system centre it.
	pub position: Option<(i32, i32)>,
	pub mode: WindowMode,
	pub resizable: bool,
	pub decorations: bool,
	pub transparent: bool,
	pub focused: bool,
	pub maximized: bool,
	pub minimized: bool,
	/// Keeps the window above all others.
	pub always_on_top: bool,
	pub cursor_visible: bool,
	/// Traps the mouse inside the window and gives relative motion.
	pub mouse_captured: bool,
	/// Keeps the system pointer inside the window (it still moves freely and gives absolute positions).
	pub cursor_confined: bool,
	/// Asks the system to flash the window; the system clears it once done.
	pub flash_request: bool,
}

impl Default for Window {
	fn default() -> Self {
		Window {
			title: String::new(),
			resolution: WindowResolution::default(),
			position: None,
			mode: WindowMode::Windowed,
			resizable: true,
			decorations: true,
			transparent: false,
			focused: true,
			maximized: false,
			minimized: false,
			always_on_top: false,
			cursor_visible: true,
			mouse_captured: false,
			cursor_confined: false,
			flash_request: false,
		}
	}
}
