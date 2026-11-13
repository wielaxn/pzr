//! The season's values for one day (spec calendar-climate C3): when the sun comes up and goes down, how warm the day is on average, how
//! much of the year's longest daylight the day has, and when it is high noon.

/// The values the natural climate reads from the season object for a day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeasonDay {
	/// Dawn and dusk, hours of the day.
	pub dawn: f64,
	pub dusk: f64,
	/// The day's mean temperature in degrees.
	pub mean_temperature: f64,
	/// The day's share of daylight, 0 to 1 (the year's shortest day to its longest).
	pub day_share: f64,
	/// The hour of high noon.
	pub high_noon: f64,
}

impl SeasonDay {
	/// The hours of daylight.
	pub fn daylight_hours(&self) -> f64 {
		self.dusk - self.dawn
	}
}
