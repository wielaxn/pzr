//! How long each step of the picture took.

use crate::stopwatch::Stopwatch;

/// The stopwatch of the picture being made, for the client's timing log. The first system of a picture starts it, the last one reads it.
pub struct PhaseTimes(pub Stopwatch);

impl Default for PhaseTimes {
	fn default() -> PhaseTimes {
		PhaseTimes(Stopwatch::start())
	}
}
