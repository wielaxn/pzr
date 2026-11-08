//! The clock the net systems run on.

use crate::types::clock::Millis;

/// The time of the tick in milliseconds on a clock the host chooses (a socket's clock, or the recorded times of a test). The host sets
/// it before it ticks; no system reads a wall clock, so a replayed run gives the same answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NetClock(pub Millis);

/// When the server's world clock started; clients see the same time of day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WorldStarted(pub Millis);

impl NetClock {
	/// The time of the tick.
	pub fn now(&self) -> Millis {
		self.0
	}
}
