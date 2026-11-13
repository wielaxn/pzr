//! The in-game clock: the time of day, the night count, the calendar date and how far one update moves them.
//!
//! The clock keeps the night count and the time of day, as the original does (spec calendar-climate K2 to K5): one
//! update adds `1 / minutes per day / 60 * m / 2` hours to the time of day, worked out in 32-bit floats in that order;
//! the night count goes up when the time of day passes 07:00; the date goes up when it passes 24:00. The time of day
//! is a 32-bit float as in the original, so a long run carries the same rounding (the whole hour a script reads
//! after 1,461 quarter-day updates depends on it). The world age in hours since 07:00 of night 0 (spec
//! oracle-capabilities O9) is derived from the two in double precision; items read it as a 32-bit float. A game
//! second passes per `minutes per day / 90` times as many real seconds (body-skills B0).
//!
//! The date starts from the start fields (`ClockStart`, K1), which the sandbox options set when a world begins.

use pz_core::CalendarDate;
use pz_core::calendar::{
	day_length_minutes_for_option, start_hour_for_option, start_year_for_option,
};

use crate::logic::age::{clock_reading_at_age, world_age_in_hours};
use crate::logic::error::ClockError;
use crate::logic::start_options::StartOptions;
use crate::types::clock_reading::ClockReading;

/// The length of a game day in real minutes when nothing sets it (spec scenario-format `setup.minutes_per_day`;
/// the sandbox option `DayLength` value 4).
pub const DEFAULT_DAY_LENGTH_MINUTES: f64 = 90.0;
/// B0 and K2: the clock advances `m / (2 * minutes per day)` game minutes per update; this is the 2.
const UPDATE_SHARE_DIVISOR: f32 = 2.0;
const MINUTES_PER_HOUR: f32 = 60.0;
const HOURS_PER_DAY: f32 = 24.0;
const SECONDS_PER_HOUR: f32 = 3600.0;
/// K4: the night count goes up when an update takes the time of day from this hour or earlier to later than it.
const NIGHT_COUNT_HOUR: f32 = 7.0;

/// The sandbox options the start fields come from (K1).
const START_YEAR_OPTION: &str = "StartYear";
const START_MONTH_OPTION: &str = "StartMonth";
const START_DAY_OPTION: &str = "StartDay";
const START_TIME_OPTION: &str = "StartTime";
const DAY_LENGTH_OPTION: &str = "DayLength";

/// K1: where the date and the time of day go when a world begins. The month and the day are counted from 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockStart {
	pub date: CalendarDate,
	pub hour: f32,
}

impl Default for ClockStart {
	/// The stock start: 9 July 1993, 09:00 (options 1, 7, 9, 2).
	fn default() -> Self {
		ClockStart {
			date: CalendarDate {
				year: 1993,
				month: 6,
				day: 8,
			},
			hour: 9.0,
		}
	}
}

/// The world clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldClock {
	nights: i32,
	hour: f32,
	minutes_per_day: f64,
	date: CalendarDate,
	start: ClockStart,
}

impl WorldClock {
	/// A clock at `age_hours` since 07:00 of night 0 with the given day length, on the stock start date.
	pub fn at_age(
		age_hours: f64,
		minutes_per_day: f64,
	) -> Result<WorldClock, ClockError> {
		check_day_length(minutes_per_day)?;
		let (nights, hour) = clock_reading_at_age(age_hours);
		let start = ClockStart::default();
		Ok(WorldClock {
			nights,
			hour: hour as f32,
			minutes_per_day,
			date: start.date,
			start,
		})
	}

	/// A clock at `nights` survived and `hour` of the day (0 up to 24).
	pub fn at(
		nights: i32,
		hour: f64,
		minutes_per_day: f64,
	) -> Result<WorldClock, ClockError> {
		WorldClock::at_age(world_age_in_hours(nights, hour), minutes_per_day)
	}

	/// Sets the time of day and the night count (O9: both are writable). The date does not change (K4).
	pub fn set_time(
		&mut self,
		nights: i32,
		hour: f64,
	) {
		self.nights = nights;
		self.hour = hour as f32;
	}

	/// The world age in hours since 07:00 of night 0.
	pub fn age_hours(&self) -> f64 {
		world_age_in_hours(self.nights, f64::from(self.hour))
	}

	/// The clock as the climate reads it.
	pub fn reading(&self) -> ClockReading {
		ClockReading {
			date: self.date(),
			hour_of_day: self.hour_of_day(),
			age_hours: self.age_hours(),
		}
	}

	/// The world age as items read it, a 32-bit float.
	pub fn item_age_hours(&self) -> f32 {
		self.age_hours() as f32
	}

	/// Whole nights survived: the count goes up at 07:00.
	pub fn nights_survived(&self) -> i32 {
		self.nights
	}

	/// The hour of the day, 0 up to but not including 24.
	pub fn hour_of_day(&self) -> f64 {
		f64::from(self.hour)
	}

	/// The whole hour of the day, 0 to 23, as the clock shows it.
	pub fn whole_hour(&self) -> i32 {
		(self.hour * SECONDS_PER_HOUR) as i32 / SECONDS_PER_HOUR as i32
	}

	/// The length of a game day in real minutes.
	pub fn minutes_per_day(&self) -> f64 {
		self.minutes_per_day
	}

	/// Changes the length of a game day. It must be a positive number.
	pub fn set_minutes_per_day(
		&mut self,
		minutes: f64,
	) -> Result<(), ClockError> {
		check_day_length(minutes)?;
		self.minutes_per_day = minutes;
		Ok(())
	}

	/// The date: year, month and day, the month and the day counted from 0.
	pub fn date(&self) -> CalendarDate {
		self.date
	}

	/// Sets the date. The time of day and the night count do not change.
	pub fn set_date(
		&mut self,
		date: CalendarDate,
	) {
		self.date = date;
	}

	/// K1: where the date and the time of day go at [`restart`](WorldClock::restart).
	pub fn start(&self) -> ClockStart {
		self.start
	}

	pub fn set_start(
		&mut self,
		start: ClockStart,
	) {
		self.start = start;
	}

	/// K1: the start fields and the day length the sandbox options say. An option the source does not have keeps
	/// what the clock has. The start applies at [`restart`](WorldClock::restart), not at once.
	pub fn apply_start_options(
		&mut self,
		options: &dyn StartOptions,
	) {
		let whole = |name| options.sandbox_whole(name);
		if let Some(year) = whole(START_YEAR_OPTION) {
			self.start.date.year = start_year_for_option(year) as i32;
		}
		if let Some(month) = whole(START_MONTH_OPTION) {
			self.start.date.month = (month - 1) as i32;
		}
		if let Some(day) = whole(START_DAY_OPTION) {
			self.start.date.day = (day - 1) as i32;
		}
		if let Some(hour) = whole(START_TIME_OPTION).and_then(start_hour_for_option) {
			self.start.hour = hour as f32;
		}
		if let Some(option) = whole(DAY_LENGTH_OPTION) {
			self.minutes_per_day = day_length_minutes_for_option(option) as f64;
		}
	}

	/// The clock of a world about to begin under these sandbox options: the start date, the time of day and the day length they say, at
	/// night 0. With the stock options it is the clock the climate plugin makes when the host gives none.
	pub fn for_new_world(options: &dyn StartOptions) -> WorldClock {
		let mut clock =
			WorldClock::at(0, f64::from(ClockStart::default().hour), DEFAULT_DAY_LENGTH_MINUTES)
				.expect("the default day length is positive");
		clock.apply_start_options(options);
		clock.restart();
		clock
	}

	/// K1: the date and the time of day go to the start fields (a world beginning). The night count stays.
	pub fn restart(&mut self) {
		self.date = self.start.date;
		self.hour = self.start.hour;
	}

	/// K2: the hours that one update with the raw multiplier adds to the time of day, worked out in 32-bit floats in
	/// the spec's order.
	pub fn hours_per_update(
		&self,
		raw_multiplier: f64,
	) -> f32 {
		let per_day_minute = 1.0 / self.minutes_per_day as f32;
		per_day_minute / MINUTES_PER_HOUR * raw_multiplier as f32 / UPDATE_SHARE_DIVISOR
	}

	/// B0: game minutes that one update with the raw multiplier moves the clock.
	pub fn game_minutes_per_update(
		&self,
		raw_multiplier: f64,
	) -> f64 {
		f64::from(self.hours_per_update(raw_multiplier)) * f64::from(MINUTES_PER_HOUR)
	}

	/// Moves the clock by one update with the raw multiplier (K2 to K4).
	pub fn advance(
		&mut self,
		raw_multiplier: f64,
	) {
		let before = self.hour;
		self.hour += self.hours_per_update(raw_multiplier);
		if before <= NIGHT_COUNT_HOUR && NIGHT_COUNT_HOUR < self.hour {
			self.nights += 1;
		}
		if self.hour >= HOURS_PER_DAY {
			self.hour -= HOURS_PER_DAY;
			self.date.next_day();
		}
	}
}

fn check_day_length(minutes: f64) -> Result<(), ClockError> {
	if minutes.is_finite() && minutes > 0.0 {
		Ok(())
	} else {
		Err(ClockError::InvalidDayLength(minutes))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_clock_reads_back_the_night_and_hour_it_was_set_to() {
		let clock = WorldClock::at(3, 13.5, DEFAULT_DAY_LENGTH_MINUTES).unwrap();
		assert_eq!(clock.age_hours(), 78.5);
		assert_eq!(clock.nights_survived(), 3);
		assert_eq!(clock.hour_of_day(), 13.5);
	}

	struct Listed(Vec<(&'static str, i64)>);

	impl StartOptions for Listed {
		fn sandbox_whole(
			&self,
			name: &str,
		) -> Option<i64> {
			self.0.iter().find(|(own, _)| *own == name).map(|(_, value)| *value)
		}
	}

	#[test]
	fn a_new_world_without_options_starts_on_the_stock_clock() {
		let stock = WorldClock::at_age(world_age_in_hours(0, 9.0), DEFAULT_DAY_LENGTH_MINUTES);
		assert_eq!(WorldClock::for_new_world(&Listed(Vec::new())), stock.unwrap());
	}

	#[test]
	fn a_new_world_starts_on_the_date_time_and_day_length_the_options_say() {
		let options =
			Listed(vec![("StartMonth", 12), ("StartDay", 25), ("StartTime", 1), ("DayLength", 1)]);
		let clock = WorldClock::for_new_world(&options);
		assert_eq!((clock.date().month, clock.date().day), (11, 24));
		assert_eq!(clock.nights_survived(), 0);
		assert!(clock.minutes_per_day() < DEFAULT_DAY_LENGTH_MINUTES);
		assert_eq!(clock.hour_of_day(), 7.0);
	}

	#[test]
	fn one_update_moves_the_clock_by_the_spec_formula() {
		// spec O9: 0.000414848 hours for m = 4.4808 at 90 minutes per day
		let mut clock = WorldClock::at(0, 9.0, 90.0).unwrap();
		let before = clock.age_hours();
		clock.advance(4.4808);
		// the spec's 0.000414848 is rounded from the multiplier it printed (4.4808)
		assert!((clock.age_hours() - before - 0.000414848).abs() < 1e-7);
	}

	#[test]
	fn game_minutes_per_update_is_m_over_twice_the_day_length() {
		let clock = WorldClock::at(0, 9.0, 60.0).unwrap();
		assert!((clock.game_minutes_per_update(6.0) - 0.05).abs() < 1e-6);
	}

	#[test]
	fn a_longer_real_day_moves_the_clock_less_per_update() {
		let short = WorldClock::at(0, 9.0, 30.0).unwrap();
		let long = WorldClock::at(0, 9.0, 120.0).unwrap();
		assert!(short.game_minutes_per_update(4.8) > long.game_minutes_per_update(4.8));
	}

	#[test]
	fn the_night_count_goes_up_at_seven_in_the_morning_and_not_at_midnight() {
		// a raw multiplier of 10,800 is one game hour at 90 minutes per day
		const ONE_GAME_HOUR_RAW: f64 = 10_800.0;
		let mut clock = WorldClock::at(2, 23.5, 90.0).unwrap();
		clock.advance(ONE_GAME_HOUR_RAW);
		assert_eq!(clock.nights_survived(), 2);
		assert!((clock.hour_of_day() - 0.5).abs() < 1e-5);
		clock.set_time(2, 6.5);
		clock.advance(ONE_GAME_HOUR_RAW);
		assert_eq!(clock.nights_survived(), 3);
		assert!((clock.hour_of_day() - 7.5).abs() < 1e-5);
	}

	#[test]
	fn midnight_moves_the_date_and_not_the_night_count() {
		let mut clock = WorldClock::at(4, 23.999, 90.0).unwrap();
		clock.set_date(CalendarDate {
			year: 1993,
			month: 0,
			day: 30,
		});
		clock.advance(100.0);
		assert_eq!(clock.date().month, 1);
		assert_eq!(clock.date().day, 0);
		assert_eq!(clock.nights_survived(), 4);
	}

	#[test]
	fn a_clock_set_to_exactly_seven_counts_a_night_at_the_next_update() {
		// K4: from a value at or below 07:00 to a value above it; the world age then jumps a day
		let mut clock = WorldClock::at(5, 7.0, 90.0).unwrap();
		clock.advance(4.5);
		assert_eq!(clock.nights_survived(), 6);
		let mut later = WorldClock::at(5, 7.5, 90.0).unwrap();
		later.advance(4.5);
		assert_eq!(later.nights_survived(), 5);
	}

	#[test]
	fn the_start_fields_apply_at_restart_only() {
		let mut clock = WorldClock::at(0, 15.0, 90.0).unwrap();
		clock.set_start(ClockStart {
			date: CalendarDate {
				year: 2000,
				month: 1,
				day: 28,
			},
			hour: 5.0,
		});
		assert_eq!(clock.date().year, 1993);
		clock.restart();
		assert_eq!(clock.date().year, 2000);
		assert_eq!(clock.hour_of_day(), 5.0);
		assert_eq!(clock.nights_survived(), 0);
	}

	#[test]
	fn the_whole_hour_cuts_the_time_of_day() {
		assert_eq!(WorldClock::at(0, 13.99, 90.0).unwrap().whole_hour(), 13);
		assert_eq!(WorldClock::at(0, 0.5, 90.0).unwrap().whole_hour(), 0);
	}

	#[test]
	fn a_day_length_must_be_positive() {
		assert!(WorldClock::at(0, 9.0, 0.0).is_err());
		assert!(WorldClock::at(0, 9.0, f64::NAN).is_err());
		let mut clock = WorldClock::at(0, 9.0, 90.0).unwrap();
		assert!(clock.set_minutes_per_day(-5.0).is_err());
		assert_eq!(clock.minutes_per_day(), 90.0);
	}
}
