//! The weather period (`getWeatherPeriod()`): the spell of rain, wind and cold that the weather generator lays on the natural climate.
//!
//! No generator is built yet (deviation D263): the period never runs, and its strengths are 0. What exists is what the shipped scripts
//! read and write: its cloud colours.

/// The state of the weather period.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WeatherPeriod {
	running: bool,
	total_strength: f32,
	current_strength: f32,
}

impl WeatherPeriod {
	/// Whether a spell is in progress.
	pub fn is_running(&self) -> bool {
		self.running
	}

	pub fn total_strength(&self) -> f32 {
		self.total_strength
	}

	pub fn current_strength(&self) -> f32 {
		self.current_strength
	}
}
