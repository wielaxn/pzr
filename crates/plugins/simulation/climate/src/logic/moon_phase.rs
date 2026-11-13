//! The moon's phase on a date, from the lunar cycle of public astronomy (the synodic month and one known new moon).
//!
//! The spec gives the moon float of the default start date (9 July 1993, a waning gibbous moon: 0.75, calendar-climate Part 4 and lighting
//! Li10) and that the float runs 0, 0.25, 0.5, 0.75, 1 over the eight phases (lighting-sky); it does not give the rule that finds the phase of a
//! date, and says the table is a day out for some nights (lighting Li21). Derived here: the eight phases are eighths of the synodic month
//! centred on the new moon, full moon, and the quarters.

use pz_core::CalendarDate;

/// The mean length of the lunar cycle in days (public astronomy).
const SYNODIC_MONTH_DAYS: f64 = 29.530_588_853;
/// A new moon: 6 January 2000, 18:14 UTC, as days from 1 January 1970 (public astronomy).
const REFERENCE_NEW_MOON_DAYS: f64 = 10_962.759_7;
/// The date is read at noon.
const NOON_SHARE: f64 = 0.5;
const PHASE_COUNT: usize = 8;
/// The moon float of each phase, from the new moon: crescent and gibbous share the values on both sides of the full moon.
const MOON_FLOAT: [f32; PHASE_COUNT] = [0.0, 0.25, 0.5, 0.75, 1.0, 0.75, 0.5, 0.25];

/// The days from 1 January 1970 to a civil date (the proleptic Gregorian calendar).
fn days_from_civil(
	year: i64,
	month: i64,
	day: i64,
) -> i64 {
	let year = if month <= 2 {
		year - 1
	} else {
		year
	};
	let era = year.div_euclid(400);
	let year_of_era = year - era * 400;
	let shifted_month = (month + 9) % 12;
	let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
	let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
	era * 146_097 + day_of_era - 719_468
}

/// The moon's phase on a date, 0 (new) to 7 (waning crescent).
// pzr:dev D283 the phase of a date comes from the mean lunar cycle, not from the stock's own phase table (which the spec says is a day out for some nights)
pub fn moon_phase_index(date: CalendarDate) -> usize {
	let days = days_from_civil(i64::from(date.year), i64::from(date.month) + 1, 1) as f64
		+ f64::from(date.day)
		+ NOON_SHARE;
	let age = (days - REFERENCE_NEW_MOON_DAYS).rem_euclid(SYNODIC_MONTH_DAYS);
	((age / SYNODIC_MONTH_DAYS * PHASE_COUNT as f64 + NOON_SHARE).floor() as usize) % PHASE_COUNT
}

/// The moon float of a phase.
pub fn moon_float(phase: usize) -> f32 {
	MOON_FLOAT[phase % PHASE_COUNT]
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
	fn the_start_date_has_a_waning_gibbous_moon() {
		let phase = moon_phase_index(date(1993, 6, 8));
		assert_eq!(phase, 5);
		assert_eq!(moon_float(phase), 0.75);
	}

	#[test]
	fn the_full_moon_of_the_fourth_of_july_1993_is_full() {
		assert_eq!(moon_float(moon_phase_index(date(1993, 6, 3))), 1.0);
	}

	#[test]
	fn the_new_moon_of_the_nineteenth_of_july_1993_is_new() {
		assert_eq!(moon_float(moon_phase_index(date(1993, 6, 18))), 0.0);
	}

	#[test]
	fn the_days_count_from_the_epoch() {
		assert_eq!(days_from_civil(1970, 1, 1), 0);
		assert_eq!(days_from_civil(2000, 1, 6), 10_962);
	}
}
