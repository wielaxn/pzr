/// How long the interface waits between two ticks of the `update` callbacks, in milliseconds (spec/ui/element-tree.md T20, T21).
pub const TICK_INTERVAL_MS: f64 = 100.0;
/// The longest gap `getMillisSinceLastUpdate` reports, in milliseconds (T21).
pub const LONGEST_REPORTED_GAP_MS: f64 = 1000.0;

/// The tick gate of the interface frame: `update` callbacks run when a tick is due, which is at most ten times a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameClock {
	/// The time the latest tick was set, in milliseconds.
	pub last_tick_ms: f64,
	/// Whether the frame in progress is a tick frame.
	pub tick: bool,
	/// What `UIManager.getMillisSinceLastUpdate()` answers.
	pub millis_since_last_update: f64,
}

impl FrameClock {
	/// Starts a frame at `now_ms`: a tick is due when at least 100 ms have passed since the last one (T21).
	pub fn begin_frame(
		&mut self,
		now_ms: f64,
	) {
		let gap = now_ms - self.last_tick_ms;
		self.tick = gap >= TICK_INTERVAL_MS;
		if self.tick {
			self.millis_since_last_update = gap.min(LONGEST_REPORTED_GAP_MS);
			self.last_tick_ms = now_ms;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_tick_comes_on_the_first_frame_at_or_after_100_ms() {
		let mut clock = FrameClock::default();
		clock.begin_frame(150.0);
		assert!(clock.tick);
		let mut ticks = 0;
		for frame in 1..=12 {
			clock.begin_frame(150.0 + f64::from(frame) * 16.667);
			ticks += u32::from(clock.tick);
		}
		assert_eq!(ticks, 2);
	}

	#[test]
	fn the_reported_gap_is_cut_at_one_second() {
		let mut clock = FrameClock::default();
		clock.begin_frame(5000.0);
		assert_eq!(clock.millis_since_last_update, 1000.0);
		clock.begin_frame(5130.0);
		assert_eq!(clock.millis_since_last_update, 130.0);
	}
}
