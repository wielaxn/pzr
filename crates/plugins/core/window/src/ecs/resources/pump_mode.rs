//! How the next pump waits.

pub use crate::logic::sdl_platform::PumpMode;

// pzr:opt D008 a frame with nothing to draw may wait for an event, so an idle client rests (client_window)
/// The loop sets this each frame: a frame with something to draw polls, an idle one may wait for an event.
#[derive(Debug, Default, Clone, Copy)]
pub struct ResourcePumpMode {
	pub mode: PumpMode,
}
