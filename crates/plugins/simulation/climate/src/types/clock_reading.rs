//! What the climate reads from the clock at one update.

use pz_core::CalendarDate;

/// Minutes in an hour, for the minute stamp.
const MINUTES_PER_HOUR: f64 = 60.0;

/// The clock as the climate sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockReading {
	pub date: CalendarDate,
	pub hour_of_day: f64,
	pub age_hours: f64,
}

impl ClockReading {
	/// The minute stamp: the whole game minutes since the world's age zero. The manager works when it has changed.
	pub fn minute_stamp(&self) -> i64 {
		(self.age_hours * MINUTES_PER_HOUR).floor() as i64
	}
}
