//! The place of a date in the year, as the season values read it.

use pz_core::CalendarDate;

/// The days of a year the season curves are laid over: a leap year's days are squeezed into it so the curves keep their shape.
const CURVE_YEAR_DAYS: f64 = 365.0;
const MONTHS_PER_YEAR: i32 = 12;

/// The days from 1 January (counted from 0) to the date; a day index past the end of its month counts on into the next (K3).
pub fn day_of_year(date: CalendarDate) -> i32 {
	let months_before: i32 = (0..date.month.rem_euclid(MONTHS_PER_YEAR))
		.map(|month| {
			CalendarDate {
				month,
				day: 0,
				..date
			}
			.days_in_month()
		})
		.sum();
	months_before + date.day
}

/// The year's length in days.
pub fn days_in_year(year: i32) -> i32 {
	(0..MONTHS_PER_YEAR)
		.map(|month| {
			CalendarDate {
				year,
				month,
				day: 0,
			}
			.days_in_month()
		})
		.sum()
}

/// The day of the year on the 365 day scale of the curves, with `offset_days` added first.
pub fn curve_day(
	date: CalendarDate,
	offset_days: i32,
) -> f64 {
	let day = f64::from(day_of_year(date) + offset_days);
	day * CURVE_YEAR_DAYS / f64::from(days_in_year(date.year))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn date(
		year: i32,
		month: i32,
		day: i32,
	) -> CalendarDate {
		CalendarDate {
			year,
			month,
			day,
		}
	}

	#[test]
	fn the_stock_start_is_the_189th_day_counting_from_zero() {
		assert_eq!(day_of_year(date(1993, 6, 8)), 189);
	}

	#[test]
	fn a_leap_year_has_a_day_more() {
		assert_eq!(days_in_year(1996), 366);
		assert_eq!(days_in_year(1993), 365);
		assert_eq!(day_of_year(date(1996, 2, 0)), 31 + 29);
	}
}
