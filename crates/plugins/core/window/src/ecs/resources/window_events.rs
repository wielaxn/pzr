//! What happened to windows in this frame.

use crate::types::window_event::WindowEvent;

/// The window events of the frame being run, in order; the flush clears and fills it each frame.
#[derive(Debug, Default)]
pub struct WindowEvents {
	pub events: Vec<WindowEvent>,
}
