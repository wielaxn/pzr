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
mod tests {
	use super::*;

	fn settings(months: i32, speed: u8, erosion_days: i32) -> ClockSettings {
		ClockSettings {
			months_since_apocalypse: months,
			speed,
			erosion_days,
		}
	}

	/// The clock at the first read, after 1 step and after 288 steps (two game days).
	fn reads(settings: ClockSettings) -> (i32, i32, i32) {
		let mut clock = ErosionClock::start(settings);
		let start = clock.value();
		clock.advance();
		let after_one = clock.value();
		for _ in 1..288 {
			clock.advance();
		}
		(start, after_one, clock.value())
	}

	#[test]
	fn the_eight_sandbox_combinations_of_the_oracle_run() {
		// TimeSinceApo, ErosionSpeed, ErosionDays -> start, after 1 step, after 288 steps (spec Evidence, clock table).
		let cases = [
			((4, 4, 0), (45, 45, 46)),
			((3, 3, 0), (60, 60, 62)),
			((2, 1, 0), (100, 100, 110)),
			((2, 4, 50), (60, 0, 4)),
			((5, 5, 0), (24, 24, 24)),
			((3, 2, 0), (100, 100, 104)),
			((1, 3, 0), (0, 0, 2)),
			((12, 4, 0), (100, 100, 101)),
		];
		for ((months, speed, erosion_days), expected) in cases {
			assert_eq!(
				reads(settings(months, speed, erosion_days)),
				expected,
				"{months} {speed} {erosion_days}"
			);
		}
	}

	#[test]
	fn the_default_clock_rises_by_one_every_two_game_days() {
		let mut clock = ErosionClock::start(ClockSettings::default());
		assert_eq!(clock.value(), 0);
		for _ in 0..287 {
			clock.advance();
		}
		assert_eq!(clock.value(), 0);
		clock.advance();
		assert_eq!(clock.value(), 1);
		for _ in 0..288 * 120 {
			clock.advance();
		}
		assert_eq!(clock.value(), 121, "the clock is not capped at 100");
	}

	#[test]
	fn with_erosion_days_the_clock_is_a_share_of_those_days() {
		let mut clock = ErosionClock::start(settings(1, 4, 10));
		for _ in 0..144 * 5 {
			clock.advance();
		}
		assert_eq!(clock.value(), 50);
	}

	#[test]
	fn a_negative_erosion_days_stops_the_clock() {
		let mut clock = ErosionClock::start(settings(12, 4, -1));
		for _ in 0..1000 {
			clock.advance();
		}
		assert_eq!(clock.value(), 0);
	}

	#[test]
	fn odd_settings_do_not_fail() {
		assert_eq!(
			ErosionClock::start(settings(4, 0, 0)).value(),
			45,
			"speed 0 counts as the default"
		);
		assert_eq!(ErosionClock::start(settings(4, 9, 0)).value(), 45);
		assert_eq!(ErosionClock::start(settings(0, 4, 0)).value(), 0);
		assert_eq!(ErosionClock::start(settings(-7, 4, 0)).value(), 0);
		assert_eq!(ErosionClock::start(settings(i32::MAX, 1, 0)).value(), 100);
		assert_eq!(
			ErosionClock::start(settings(i32::MAX, 4, i32::MAX)).value(),
			100
		);
	}
}
