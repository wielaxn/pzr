//! The client's update clock as a resource: how many updates this frame owes.

use std::time::Duration;

use crate::logic::tick::{FrameTicks, TickDriver};

/// The fixed-rate update clock of the client (60 per second) and what the current frame owes it. The loop calls [`ClientTicks::advance`]
/// with the real time since the last frame before running the frame's stages.
#[derive(Debug)]
pub struct ClientTicks {
	driver: TickDriver,
	frame: FrameTicks,
}

impl Default for ClientTicks {
	fn default() -> Self {
		ClientTicks {
			driver: TickDriver::for_client(),
			frame: FrameTicks {
				ticks: 0,
				blend: 0.0,
				dropped: Duration::ZERO,
				elapsed: Duration::ZERO,
			},
		}
	}
}

impl ClientTicks {
	/// Adds the time since the previous frame and works out this frame's updates.
	pub fn advance(
		&mut self,
		elapsed: Duration,
	) {
		self.frame = self.driver.advance(elapsed);
	}

	/// The updates this frame runs.
	pub fn due(&self) -> FrameTicks {
		self.frame
	}

	/// The updates run so far.
	pub fn total_ticks(&self) -> u64 {
		self.driver.total_ticks()
	}
}
