//! Events the pump took from the window library and the flush has not yet handed to the world.

use crate::logic::sdl_platform::QueuedEvent;

#[derive(Debug, Default)]
pub struct PlatformQueue {
	pub events: Vec<QueuedEvent>,
}
