//! The calendar of the world clock: the date, the month lengths, and what the start options mean.
//!
//! Spec `spec/sim/calendar-climate.md` part 1 (K1, K3, K6). The date is a year, a month and a day, with the month
//! and the day counted from 0 as the clock shows them. The date moves at midnight ([`CalendarDate::next_day`]);
//! the time of day, the night count and the update step belong to the clock that owns the date.

/// K1: the first year of the game; `StartYear` n starts in `FIRST_YEAR + n - 1`.
pub const FIRST_YEAR: i64 = 1993;
/// K1: the start hour of the day for `StartTime` 1 to 9.
const START_HOURS: [i64; 9] = [7, 9, 12, 14, 17, 21, 0, 2, 5];
/// K1: day lengths for `DayLength` 1 to 4, in minutes.
const SHORT_DAY_MINUTES: [i64; 4] = [15, 30, 60, 90];
/// K1: from `DayLength` 5 up, the day is `(value - DAY_LENGTH_HOURS_OFFSET)` hours.
const DAY_LENGTH_HOURS_OFFSET: i64 = 3;
const MINUTES_PER_HOUR: i64 = 60;

const MONTHS_PER_YEAR: i32 = 12;
const FEBRUARY: i32 = 1;
/// K3: the days of each month in a year that is not a leap year.
const DAYS_IN_MONTH: [i32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// K1: the length of a game day in real minutes for a `DayLength` option value.
pub fn day_length_minutes_for_option(value: i64) -> i64 {
	match usize::try_from(value - 1)
		.ok()
		.and_then(|i| SHORT_DAY_MINUTES.get(i))
	{
		Some(minutes) => *minutes,
		None => (value - DAY_LENGTH_HOURS_OFFSET) * MINUTES_PER_HOUR,
	}
}

/// K1: the calendar year a `StartYear` option value starts in.
pub fn start_year_for_option(value: i64) -> i64 {
	FIRST_YEAR + value - 1
}

/// K1: the hour of the day a `StartTime` option value starts at (1 to 9), or `None` for another value.
pub fn start_hour_for_option(value: i64) -> Option<i64> {
	let index = usize::try_from(value.checked_sub(1)?).ok()?;
	START_HOURS.get(index).copied()
}

/// K3: Gregorian leap years (every fourth year except centuries not divisible by 400).
pub fn is_leap_year(year: i32) -> bool {
	year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// A date as the clock holds it: the month and the day counted from 0. The fields can be set to values past the end
/// of the month or the year (a script can; so can a start date such as 31 February), and the next midnight then
/// rolls over (K3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CalendarDate {
	pub year: i32,
	pub month: i32,
	pub day: i32,
}

impl CalendarDate {
	/// K3: the days the month of this date has.
	pub fn days_in_month(self) -> i32 {
		let month = self.month.rem_euclid(MONTHS_PER_YEAR);
		let leap_day = i32::from(month == FEBRUARY && is_leap_year(self.year));
		DAYS_IN_MONTH[month as usize] + leap_day
	}

	/// K3: the date after midnight. The day goes up by one; at or past the end of the month the day goes to 0 and the
	/// month up by one, and a month past 11 goes to 0 with the year up by one.
	pub fn next_day(&mut self) {
		self.day += 1;
		if self.day < self.days_in_month() {
			return;
		}
		self.day = 0;
		self.month += 1;
		if self.month >= MONTHS_PER_YEAR {
			self.month = 0;
			self.year += 1;
		}
	}

	/// K6: the fields of the clock's calendar object. It is built from the year, the month and the day *index* used as
	/// the day of the month, with overflow carried over (index 30 of February 1993 reads 2 March), so its weekday and
	/// day of year are those of the day before the displayed date. A quirk of the original.
	pub fn calendar_fields(self) -> CalendarFields {
		let year = self.year + self.month.div_euclid(MONTHS_PER_YEAR);
		let month = self.month.rem_euclid(MONTHS_PER_YEAR) + 1;
		let day_number = days_from_civil(year, month, 1) + i64::from(self.day) - 1;
		let (year, month, day) = civil_from_days(day_number);
		CalendarFields {
			year,
			month: month - 1,
			day_of_month: day,
			day_of_year: (day_number - days_from_civil(year, 1, 1) + 1) as i32,
			day_of_week: (day_number + THURSDAY_OFFSET).rem_euclid(7) as i32 + 1,
		}
	}
}

/// 1 January 1970 was a Thursday: with Sunday as 0, a day number counted from then has this offset to its weekday.
const THURSDAY_OFFSET: i64 = 4;

/// The fields a calendar object reports, month counted from 0, weekday from 1 for Sunday.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarFields {
	pub year: i32,
	pub month: i32,
	pub day_of_month: i32,
	pub day_of_year: i32,
	pub day_of_week: i32,
}

/// The field numbers a script asks a calendar for (K6).
pub mod field {
	pub const YEAR: i32 = 1;
	pub const MONTH: i32 = 2;
	pub const DAY_OF_MONTH: i32 = 5;
	pub const DAY_OF_YEAR: i32 = 6;
	pub const DAY_OF_WEEK: i32 = 7;
}

impl CalendarFields {
	/// The value of a field by its number, or `None` for a field this calendar does not report.
	pub fn get(self, field_number: i32) -> Option<i32> {
		match field_number {
			field::YEAR => Some(self.year),
			field::MONTH => Some(self.month),
			field::DAY_OF_MONTH => Some(self.day_of_month),
			field::DAY_OF_YEAR => Some(self.day_of_year),
			field::DAY_OF_WEEK => Some(self.day_of_week),
			_ => None,
		}
	}
}

/// Days from 1 January 1970 to a date of the proleptic Gregorian calendar (`month` 1 to 12).
fn days_from_civil(year: i32, month: i32, day: i32) -> i64 {
	let year = i64::from(year) - i64::from(month <= 2);
	let era = year.div_euclid(400);
	let year_of_era = year - era * 400;
	let shifted_month = i64::from((month + 9) % 12);
	let day_of_year = (153 * shifted_month + 2) / 5 + i64::from(day) - 1;
	let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
	era * 146_097 + day_of_era - 719_468
}

/// The date (year, month 1 to 12, day) of a day number counted from 1 January 1970.
fn civil_from_days(days: i64) -> (i32, i32, i32) {
	let shifted = days + 719_468;
	let era = shifted.div_euclid(146_097);
	let day_of_era = shifted - era * 146_097;
	let year_of_era =
		(day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
	let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
	let shifted_month = (5 * day_of_year + 2) / 153;
	let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
	let month = if shifted_month < 10 {
		shifted_month + 3
	} else {
		shifted_month - 9
	};
	let year = year_of_era + era * 400 + i64::from(month <= 2);
	(year as i32, month as i32, day as i32)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn date(year: i32, month: i32, day: i32) -> CalendarDate {
		CalendarDate { year, month, day }
	}

	#[test]
	fn the_start_options_map_as_the_spec_says() {
		assert_eq!(start_year_for_option(1), 1993);
		assert_eq!(start_year_for_option(100), 2092);
		assert_eq!(start_hour_for_option(2), Some(9));
		assert_eq!(start_hour_for_option(7), Some(0));
		assert_eq!(start_hour_for_option(0), None);
		assert_eq!(start_hour_for_option(10), None);
		assert_eq!(day_length_minutes_for_option(1), 15);
		assert_eq!(day_length_minutes_for_option(4), 90);
		assert_eq!(day_length_minutes_for_option(5), 120);
		assert_eq!(day_length_minutes_for_option(27), 1440);
	}

	#[test]
	fn leap_years_are_the_gregorian_ones() {
		for year in [1992, 1996, 2000, 2096, 2400] {
			assert!(is_leap_year(year), "{year}");
		}
		for year in [1900, 2100, 2200, 1993] {
			assert!(!is_leap_year(year), "{year}");
		}
	}

	#[test]
	fn midnight_at_the_end_of_a_month_starts_the_next_one() {
		let mut day = date(1993, 0, 30);
		day.next_day();
		assert_eq!(day, date(1993, 1, 0));
		let mut february = date(1996, 1, 27);
		february.next_day();
		assert_eq!(february, date(1996, 1, 28));
		february.next_day();
		assert_eq!(february, date(1996, 2, 0));
	}

	#[test]
	fn midnight_at_the_end_of_a_year_starts_the_next_one() {
		let mut day = date(1993, 11, 30);
		day.next_day();
		assert_eq!(day, date(1994, 0, 0));
	}

	#[test]
	fn a_day_index_past_the_end_of_the_month_rolls_over_at_midnight() {
		let mut day = date(1993, 1, 30);
		day.next_day();
		assert_eq!(day, date(1993, 2, 0));
	}

	#[test]
	fn the_calendar_object_of_the_stock_start_reads_the_day_before() {
		// 9 July 1993 is day index 8 of month 6: the calendar reads 8 July, a Thursday, day 189 of the year.
		let fields = date(1993, 6, 8).calendar_fields();
		assert_eq!(fields.get(field::YEAR), Some(1993));
		assert_eq!(fields.get(field::MONTH), Some(6));
		assert_eq!(fields.get(field::DAY_OF_MONTH), Some(8));
		assert_eq!(fields.get(field::DAY_OF_YEAR), Some(189));
		assert_eq!(fields.get(field::DAY_OF_WEEK), Some(5));
		assert_eq!(fields.get(99), None);
	}

	#[test]
	fn the_calendar_object_carries_an_overflowing_day_over() {
		// index 30 of February 1993 reads 2 March
		let fields = date(1993, 1, 30).calendar_fields();
		assert_eq!((fields.month, fields.day_of_month), (2, 2));
		// index 0 is the day before the first
		let fields = date(1993, 0, 0).calendar_fields();
		assert_eq!(
			(fields.year, fields.month, fields.day_of_month),
			(1992, 11, 31)
		);
	}
}
