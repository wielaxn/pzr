//! The erosion clock (spec `spec/data/erosion.md`, R52, R53): a whole number that starts from the sandbox settings and
//! rises as game time passes, one timer step every ten game minutes.
//!
//! The values come from whole-number arithmetic, so no float rounding is in doubt.

/// R52: the time unit of the clock for `ErosionSpeed` 1 to 5. One clock unit is `unit / 144` game days.
const TIME_UNITS: [i64; 5] = [28, 72, 144, 288, 720];
const DEFAULT_SPEED: u8 = 4;
/// Timer steps in a game day (one every ten game minutes).
const STEPS_PER_DAY: i64 = 144;
/// Game days of the apocalypse a `TimeSinceApo` month counts for.
const DAYS_PER_MONTH: i64 = 30;
/// The clock value of a finished growth.
const FULL_CLOCK: i64 = 100;

/// The sandbox options that fix the clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockSettings {
	/// `TimeSinceApo`: months since the apocalypse at the start (1 is the first month).
	pub months_since_apocalypse: i32,
	/// `ErosionSpeed` 1 to 5 (4 is the default); another number counts as the default.
	pub speed: u8,
	/// `ErosionDays`: days for a whole growth; 0 uses the speed, below 0 stops the clock.
	pub erosion_days: i32,
}

impl Default for ClockSettings {
	fn default() -> Self {
		ClockSettings {
			months_since_apocalypse: 1,
			speed: DEFAULT_SPEED,
			erosion_days: 0,
		}
	}
}

impl ClockSettings {
	/// R52: the time unit of the speed.
	fn time_unit(&self) -> i64 {
		let speed = if (1..=5).contains(&self.speed) {
			self.speed
		} else {
			DEFAULT_SPEED
		};
		TIME_UNITS[usize::from(speed) - 1]
	}

	/// R52: the clock at the first read.
	fn start_value(&self) -> i64 {
		let days = (i64::from(self.months_since_apocalypse) - 1).max(0) * DAYS_PER_MONTH;
		let value = match self.erosion_days {
			0 => days * STEPS_PER_DAY / self.time_unit(),
			erosion_days if erosion_days > 0 => days * FULL_CLOCK / i64::from(erosion_days),
			_ => 0,
		};
		value.min(FULL_CLOCK)
	}
}

/// The clock of one world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErosionClock {
	settings: ClockSettings,
	steps: i64,
	value: i64,
}

impl ErosionClock {
	/// A clock at its start value (R52).
	pub fn start(settings: ClockSettings) -> ErosionClock {
		ErosionClock {
			settings,
			steps: 0,
			value: settings.start_value(),
		}
	}

	/// The clock value, a whole number from 0 that keeps counting past 100.
	pub fn value(&self) -> i32 {
		i32::try_from(self.value).unwrap_or(i32::MAX)
	}

	/// R53: one timer step, ten game minutes.
	pub fn advance(&mut self) {
		self.steps += 1;
		let erosion_days = i64::from(self.settings.erosion_days);
		if erosion_days < 0 {
			return;
		}
		if erosion_days > 0 {
			self.value = self.steps * FULL_CLOCK / (STEPS_PER_DAY * erosion_days);
		} else if self.steps >= self.settings.time_unit() {
			self.value += 1;
			self.steps = 0;
		}
	}
}

#[cfg(test)]
mod tests;
