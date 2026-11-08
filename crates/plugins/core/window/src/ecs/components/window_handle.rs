//! The link from a window entity to the real window.

use crate::ecs::components::window::Window;

/// Added once the real window exists. The window itself lives in the backend, which only the main thread may touch; this carries its
/// number there and the configuration that was last applied, so the update system changes only what differs.
#[derive(Debug, Clone)]
pub struct WindowHandle {
	pub sdl_id: u32,
	pub applied: Window,
}
