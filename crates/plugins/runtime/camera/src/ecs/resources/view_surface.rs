//! The size of the window the camera's picture goes into.

use crate::logic::view_geometry::WindowSize;

/// The window's pixel size; empty until the program has opened the window. The camera notices a change every frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewSurface(pub Option<WindowSize>);
