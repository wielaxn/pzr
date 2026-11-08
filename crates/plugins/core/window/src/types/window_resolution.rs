//! The size of a window's drawing area.

/// Width and height in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowResolution {
	pub width: u32,
	pub height: u32,
}

impl Default for WindowResolution {
	fn default() -> Self {
		WindowResolution {
			width: 1280,
			height: 720,
		}
	}
}
