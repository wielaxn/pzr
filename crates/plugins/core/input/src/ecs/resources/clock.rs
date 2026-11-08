//! The clock input events are stamped with and gestures are timed by.

/// Milliseconds on the clock the runner keeps. The backend stamps events with `now_ms`; `tick_start_ms` is where the frame being
/// processed began, which the offsets inside a frame count from. Tests set both by hand, so no test needs to sleep.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ResourceInputClock {
	pub now_ms: f64,
	pub tick_start_ms: f64,
}

impl ResourceInputClock {
	/// Starts a frame at `now_ms`.
	pub fn begin_frame(
		&mut self,
		now_ms: f64,
	) {
		self.now_ms = now_ms;
		self.tick_start_ms = now_ms;
	}
}
