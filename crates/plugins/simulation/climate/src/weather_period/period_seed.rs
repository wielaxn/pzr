//! The seed of the generator that draws a period or a day's fog (spec weather WP-R).

use super::period_request::FrontDate;
use crate::logic::java_random::JavaRandom;

const YEAR_ORIGIN: i64 = 1990;
const YEAR_FACTOR: i64 = 100_000;
const MONTH_DAY_FACTOR: i64 = 1234;
const YEAR_MONTH_FACTOR: i64 = 10_000;

/// The generator for a date, seeded from the date and two of the world's offsets (periods: `A` then `B`, the fog roll: `C` then `D`).
pub fn generator_for_date(
	date: FrontDate,
	first_offset: f64,
	second_offset: f64,
) -> JavaRandom {
	let years = i64::from(date.year) - YEAR_ORIGIN;
	let month = i64::from(date.month);
	let day = i64::from(date.day);
	let offset_gap = second_offset as i64 - first_offset as i64;
	JavaRandom::new(
		years * YEAR_FACTOR
			+ month * day * MONTH_DAY_FACTOR
			+ years * month * YEAR_MONTH_FACTOR
			+ offset_gap * day,
	)
}
