//! The window handles a graphics API makes its surface from.

// The only unsafe code of this file: two marker impls for `WindowSurface`, with the reason at each.
#![allow(unsafe_code)]

use raw_window_handle::{
	DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};

/// The window handles for a graphics surface. It holds its own reference to the window, so the window cannot be destroyed while a
/// surface made from it is alive.
pub struct WindowSurface {
	window: sdl3::video::Window,
}

impl WindowSurface {
	pub(crate) fn new(window: sdl3::video::Window) -> WindowSurface {
		WindowSurface {
			window,
		}
	}
}

// SAFETY: a graphics API asks for these bounds on anything a surface is made from, but only reads the two handles while the surface is
// being made, and drops the value together with the surface. The client makes and drops its surface on the thread that owns the window
// (the main thread) and never moves it elsewhere, which is what the window library requires for the window's own calls.
unsafe impl Send for WindowSurface {}
// SAFETY: see the `Send` impl above; no method here mutates the window.
unsafe impl Sync for WindowSurface {}

impl HasWindowHandle for WindowSurface {
	fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
		self.window.window_handle()
	}
}

impl HasDisplayHandle for WindowSurface {
	fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
		self.window.display_handle()
	}
}
