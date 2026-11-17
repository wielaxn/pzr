//! The season's values of a date, from curves over the year (spec calendar-climate C3).
//!
//! The spec takes the season values as inputs and leaves their rule open (QUESTIONS sim.climate.season.001). What the oracle gives:
//! - **derived** (spec C3 and erosion R40 to R42 name the mechanism): the day share is a triangle between the winter and summer solstice
//!   (22 December and 22 June); the mean temperature follows a cosine between the coldest and the hottest temperature of the `Temperature`
//!   setting, hottest 31 days after the summer solstice; the high noon is the middle of the day's light (measured on the sky colour: the day
//!   colour holds until two hours after it; the 12.5 of calendar-climate C3 does not fit it, QUESTIONS sim.climate.highnoon.001).
//! - **fitted** (no rule is known): the amplitude and offset of that cosine, and dawn and dusk as the first and third harmonics of the year.
//!   Fitted on the probe days of 1993 (the 13 monthly samples `l1_*` for dawn and dusk, the 86 consecutive days `k7_climate` for the mean).
//!   Hold-out: dawn and dusk fitted on the monthly samples alone read the 86 days within 0.023 and 0.027 hours; the mean fitted on one half of
//!   the 86 days reads the other within 0.007 degrees. The days of the year the samples do not cover (October to June for the mean) are not
//!   checked; the values there are extrapolated.

use std::f64::consts::TAU;

use pz_core::CalendarDate;

use super::day_of_year::curve_day;
use super::season_day::SeasonDay;
use super::temperature_setting::TemperatureRange;

/// Days of the curve year, and the solstices' places in it (the 22nd of June is the 172nd day counting from 0).
const CURVE_YEAR_DAYS: f64 = 365.0;
const SUMMER_SOLSTICE_DAY: f64 = 172.0;
/// The share of daylight falls by one over this many days from the summer solstice to the winter one (derived, C3).
const SOLSTICE_SPAN_DAYS: f64 = 183.0;
/// C3 (source only): the hottest day comes this many days after the summer solstice.
const HOTTEST_DAY_LAG_DAYS: f64 = 31.0;
/// fitted: the cosine's amplitude as a multiple of half the temperature range, and its offset from the middle of the range, in degrees.
const MEAN_AMPLITUDE_SCALE: f64 = 1.0318;
const MEAN_OFFSET_DEGREES: f64 = -0.0689;

/// A curve over the year: `level + cos1 cos(w x) + sin1 sin(w x) + cos3 cos(3 w x) + sin3 sin(3 w x)`, `x` the day of the curve year.
struct YearCurve {
	level: f64,
	cos1: f64,
	sin1: f64,
	cos3: f64,
	sin3: f64,
}

impl YearCurve {
	fn at(
		&self,
		day: f64,
	) -> f64 {
		let angle = TAU * day / CURVE_YEAR_DAYS;
		self.level
			+ self.cos1 * angle.cos()
			+ self.sin1 * angle.sin()
			+ self.cos3 * (3.0 * angle).cos()
			+ self.sin3 * (3.0 * angle).sin()
	}
}

/// fitted: dawn over the year of 1993 (hold-out above).
// pzr:dev D282 dawn, dusk and the day's mean temperature are curves fitted to the 1993 probe days, not the season object's own rule, and ignore the year's noise
const DAWN_CURVE: YearCurve = YearCurve {
	level: 7.50107,
	cos1: 0.50543,
	sin1: -0.08763,
	cos3: -0.06856,
	sin3: 0.05242,
};
/// fitted: dusk over the year of 1993 (hold-out above).
const DUSK_CURVE: YearCurve = YearCurve {
	level: 19.50199,
	cos1: -2.08992,
	sin1: 0.3767,
	cos3: -0.07438,
	sin3: 0.05336,
};

/// The day's share of daylight: 1 on the summer solstice, falling in a straight line to 0 on the winter one.
fn day_share(day: f64) -> f64 {
	let apart = (day - SUMMER_SOLSTICE_DAY).abs();
	let apart = apart.min(CURVE_YEAR_DAYS - apart);
	(1.0 - apart / SOLSTICE_SPAN_DAYS).clamp(0.0, 1.0)
}

/// The day's mean temperature.
fn mean_temperature(
	day: f64,
	range: TemperatureRange,
) -> f64 {
	let phase = TAU * (day - SUMMER_SOLSTICE_DAY - HOTTEST_DAY_LAG_DAYS) / CURVE_YEAR_DAYS;
	range.middle() + MEAN_OFFSET_DEGREES + range.half_span() * MEAN_AMPLITUDE_SCALE * phase.cos()
}

/// The season's values on the date `offset_days` after `date`.
pub fn season_day(
	date: CalendarDate,
	offset_days: i32,
	range: TemperatureRange,
) -> SeasonDay {
	let day = curve_day(date, offset_days);
	let (dawn, dusk) = (DAWN_CURVE.at(day), DUSK_CURVE.at(day));
	SeasonDay {
		dawn,
		dusk,
		mean_temperature: mean_temperature(day, range),
		day_share: day_share(day),
		high_noon: (dawn + dusk) / 2.0,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const START: CalendarDate = CalendarDate {
		year: 1993,
		month: 6,
		day: 8,
	};

	fn default_range() -> TemperatureRange {
		TemperatureRange::for_setting(3)
	}

	#[test]
	fn the_stock_start_day_has_the_measured_values() {
		let today = season_day(START, 0, default_range());
		assert!((today.dawn - 7.05).abs() < 0.04, "{}", today.dawn);
		assert!((today.dusk - 21.58).abs() < 0.04, "{}", today.dusk);
		assert!((today.mean_temperature - 24.96).abs() < 0.03, "{}", today.mean_temperature);
		assert!((today.day_share - (1.0 - 17.0 / 183.0)).abs() < 1e-9, "{}", today.day_share);
	}

	#[test]
	fn the_third_of_october_has_the_measured_dawn_and_dusk() {
		let october = CalendarDate {
			year: 1993,
			month: 9,
			day: 2,
		};
		let day = season_day(october, 0, default_range());
		assert!((day.dawn - 7.63).abs() < 0.04, "{}", day.dawn);
		assert!((day.dusk - 19.12).abs() < 0.04, "{}", day.dusk);
	}

	#[test]
	fn the_summer_days_are_longer_than_the_winter_days() {
		let june = season_day(
			CalendarDate {
				year: 1993,
				month: 5,
				day: 21,
			},
			0,
			default_range(),
		);
		let december = season_day(
			CalendarDate {
				year: 1993,
				month: 11,
				day: 21,
			},
			0,
			default_range(),
		);
		assert!(june.daylight_hours() > december.daylight_hours() + 4.0);
		assert!(june.mean_temperature > december.mean_temperature + 20.0);
		assert!(december.day_share < 0.01);
	}
}
