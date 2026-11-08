//! How a window sits on the screen.

/// The mode of a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowMode {
	#[default]
	Windowed,
	BorderlessFullscreen,
	Fullscreen,
}

impl WindowMode {
	/// Whether the window covers the screen.
	pub fn is_fullscreen(self) -> bool {
		self != WindowMode::Windowed
	}
}
