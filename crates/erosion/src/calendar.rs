//! The calendar of seasons (spec `spec/data/erosion.md`, R40 to R46): which season a game date is in, how many days
//! into it and how long it is. The seasons of a year come from the season noise and the `Temperature` setting.
//!
//! Day counts are calendar days, so they do not depend on the host's time zone (quirk Q064, kept gap, R44).

use crate::noise::LayeredNoise;
use crate::season::{Season, SeasonOnDate};

/// R40: the sandbox `Temperature` setting 1 to 5 as (coldest, hottest) temperature; 3 is the default.
const TEMPERATURES: [(f32, f32); 5] = [
	(-10.0, 15.0),
	(-5.0, 20.0),
	(0.0, 25.0),
	(7.0, 29.0),
	(15.0, 33.0),
];
pub const DEFAULT_TEMPERATURE_SETTING: u8 = 3;
/// R42: the solstices the winter and summer are laid around (December 22 and June 22).
const WINTER_SOLSTICE: (u32, u32) = (12, 22);
const SUMMER_SOLSTICE: (u32, u32) = (6, 22);
/// R42: season length in days is `floor(BASE + BASE * modifier + SPREAD * noise)`.
const BASE_DAYS: f32 = 40.0;
const NOISE_SPREAD_DAYS: f32 = 20.0;
/// R42: noise positions of the winter and summer starts and ends: `(offset + year, fixed)` or `(fixed, offset + year)`.
const WINTER_NOISE_POSITION: f32 = 64.0;
const SUMMER_NOISE_POSITION: f32 = 128.0;
/// R42: temperature modifiers (below zero for the winter's cold, per degree).
const MODIFIER_BELOW_ZERO: f32 = 0.05;
const MODIFIER_FROM_ZERO: f32 = 0.02;

/// A date as the game's season object takes it (R41): the month 0 to 11 and a day number that is read as an ordinary
/// calendar day, so day 0 is the last day of the previous month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameDate {
	pub year: i32,
	pub month: u32,
	pub day: i32,
}

impl GameDate {
	/// The date as a count of days from 1 January 1970.
	fn day_number(self) -> i64 {
		days_from_civil(i64::from(self.year), i64::from(self.month) + 1, 1) + i64::from(self.day)
			- 1
	}
}

/// The seasons of any year, for one `Temperature` setting.
#[derive(Debug, Clone)]
pub struct SeasonCalendar<'a> {
	noise: &'a LayeredNoise,
	winter_modifier: f32,
	summer_modifier: f32,
}

/// The first day numbers of the four seasons that start in one year.
#[derive(Debug, Clone, Copy)]
struct YearStarts {
	spring: i64,
	summer: i64,
	autumn: i64,
	winter: i64,
}

impl<'a> SeasonCalendar<'a> {
	/// The calendar for a `Temperature` setting (1 to 5; another number counts as the default 3) over the season
	/// noise.
	pub fn new(season_noise: &'a LayeredNoise, temperature_setting: u8) -> SeasonCalendar<'a> {
		let setting = if (1..=5).contains(&temperature_setting) {
			temperature_setting
		} else {
			DEFAULT_TEMPERATURE_SETTING
		};
		let index = usize::from(setting - 1);
		let (coldest, hottest) = TEMPERATURES[index];
		SeasonCalendar {
			noise: season_noise,
			winter_modifier: season_modifier(-coldest, coldest < 0.0),
			summer_modifier: season_modifier(hottest, hottest < 0.0),
		}
	}

	/// R42, R44: the season of a game date, the days since its start and its length.
	pub fn season_on(&self, date: GameDate) -> SeasonOnDate {
		let today = date.day_number();
		let mut starts: Vec<(i64, Season)> = (date.year - 1..=date.year + 1)
			.flat_map(|year| self.starts_of(year))
			.collect();
		starts.sort_by_key(|&(first_day, _)| first_day);
		let current = starts
			.iter()
			.rposition(|&(first_day, _)| first_day <= today)
			.unwrap_or(0);
		let (first_day, season) = starts[current];
		let next_first_day = starts.get(current + 1).map_or(first_day, |&(day, _)| day);
		SeasonOnDate {
			season,
			day: (today - first_day) as i32,
			length: (next_first_day - first_day) as i32,
		}
	}

	/// The first days of the seasons that start in the year, with their seasons.
	pub fn starts_of(&self, year: i32) -> [(i64, Season); 4] {
		let starts = self.year_starts(year);
		[
			(starts.spring, Season::Spring),
			(starts.summer, Season::Summer),
			(starts.autumn, Season::Autumn),
			(starts.winter, Season::Winter),
		]
	}

	/// R42: spring begins on the day the winter of the year before ends, summer and winter are laid around their
	/// solstices, autumn begins on the day the summer ends (checked against every date of 1970 to 2060).
	fn year_starts(&self, year: i32) -> YearStarts {
		let year_offset = year as f32;
		let before_winter = self.season_days(
			self.winter_modifier,
			WINTER_NOISE_POSITION + year_offset,
			WINTER_NOISE_POSITION,
		);
		let before_summer = self.season_days(
			self.summer_modifier,
			SUMMER_NOISE_POSITION + year_offset,
			SUMMER_NOISE_POSITION,
		);
		let after_summer = self.season_days(
			self.summer_modifier,
			SUMMER_NOISE_POSITION,
			SUMMER_NOISE_POSITION + year_offset,
		);
		let last_winter = year - 1;
		let after_last_winter = self.season_days(
			self.winter_modifier,
			WINTER_NOISE_POSITION,
			WINTER_NOISE_POSITION + last_winter as f32,
		);
		YearStarts {
			spring: solstice(last_winter, WINTER_SOLSTICE) + after_last_winter,
			summer: solstice(year, SUMMER_SOLSTICE) - before_summer,
			autumn: solstice(year, SUMMER_SOLSTICE) + after_summer,
			winter: solstice(year, WINTER_SOLSTICE) - before_winter,
		}
	}

	/// R42: `floor(40 + 40 w + 20 noise(a, b))` days, in 32-bit floats.
	fn season_days(&self, modifier: f32, noise_x: f32, noise_y: f32) -> i64 {
		let days =
			BASE_DAYS + BASE_DAYS * modifier + NOISE_SPREAD_DAYS * self.noise.at(noise_x, noise_y);
		days.floor() as i64
	}
}

/// R42: `0.05 * degrees` for a temperature below zero, `0.02 * degrees` otherwise (`degrees` is the winter's cold
/// as a positive number, or the summer's heat).
fn season_modifier(degrees: f32, below_zero: bool) -> f32 {
	if below_zero {
		MODIFIER_BELOW_ZERO * degrees
	} else {
		MODIFIER_FROM_ZERO * degrees
	}
}

fn solstice(year: i32, (month, day): (u32, u32)) -> i64 {
	days_from_civil(i64::from(year), i64::from(month), i64::from(day))
}

/// Days from 1 January 1970 of a calendar date (month 1 to 12, day 1 to 31); proleptic Gregorian calendar.
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
	let year = if month <= 2 { year - 1 } else { year };
	let era = year.div_euclid(400);
	let year_of_era = year - era * 400;
	let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
	let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
	era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests;
