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
mod tests {
	use super::*;
	use crate::tables::SpecTables;

	const CALENDAR_TSV: &str = include_str!("../../../../spec/data/erosion-calendar.tsv");

	fn tables() -> SpecTables {
		SpecTables::built_in().expect("the spec tables parse")
	}

	fn on(calendar: &SeasonCalendar<'_>, year: i32, month: u32, day: i32) -> SeasonOnDate {
		calendar.season_on(GameDate { year, month, day })
	}

	#[test]
	fn day_numbers_count_from_1_january_1970() {
		assert_eq!(days_from_civil(1970, 1, 1), 0);
		assert_eq!(days_from_civil(1969, 12, 31), -1);
		assert_eq!(days_from_civil(2000, 3, 1), 11_017);
		assert_eq!(days_from_civil(1993, 7, 9), 8_590);
		assert_eq!(
			days_from_civil(2024, 3, 1) - days_from_civil(2024, 2, 1),
			29
		);
		assert_eq!(
			days_from_civil(2100, 3, 1) - days_from_civil(2100, 2, 1),
			28
		);
	}

	#[test]
	fn game_day_zero_is_the_last_day_of_the_month_before() {
		let zero = GameDate {
			year: 1993,
			month: 6,
			day: 0,
		};
		let last_of_june = GameDate {
			year: 1993,
			month: 5,
			day: 30,
		};
		assert_eq!(zero.day_number(), last_of_june.day_number());
		let january_zero = GameDate {
			year: 1994,
			month: 0,
			day: 0,
		};
		assert_eq!(january_zero.day_number(), days_from_civil(1993, 12, 31));
	}

	#[test]
	fn the_default_start_is_day_86_of_a_142_day_summer() {
		// 9 July 1993 is the game date (1993, month 6, day number 8).
		let tables = tables();
		let calendar = SeasonCalendar::new(&tables.season_noise, DEFAULT_TEMPERATURE_SETTING);
		assert_eq!(
			on(&calendar, 1993, 6, 8),
			SeasonOnDate {
				season: Season::Summer,
				day: 86,
				length: 142
			}
		);
	}

	#[test]
	fn the_seasons_of_1970_start_where_the_oracle_calendar_has_them() {
		let tables = tables();
		let calendar = SeasonCalendar::new(&tables.season_noise, DEFAULT_TEMPERATURE_SETTING);
		// (month 1 to 12, day, season, season day, length) at the first date of each run in 1970.
		let expected = [
			(1, 1, Season::Winter, 62, 96),
			(2, 4, Season::Spring, 0, 63),
			(4, 8, Season::Summer, 0, 147),
			(9, 2, Season::Autumn, 0, 57),
			(10, 29, Season::Winter, 0, 107),
		];
		for (month, day, season, day_in_season, length) in expected {
			let found = on(&calendar, 1970, month - 1, day);
			assert_eq!(
				found,
				SeasonOnDate {
					season,
					day: day_in_season,
					length
				},
				"{month}-{day}"
			);
		}
	}

	#[test]
	fn a_season_ends_the_day_before_the_next_one_starts() {
		let tables = tables();
		let calendar = SeasonCalendar::new(&tables.season_noise, DEFAULT_TEMPERATURE_SETTING);
		let last_winter_day = on(&calendar, 1970, 1, 3);
		assert_eq!(
			(last_winter_day.season, last_winter_day.day + 1),
			(Season::Winter, 62 + 34)
		);
		assert_eq!(last_winter_day.length, 96);
	}

	fn days_in_month(year: i32, month: u32) -> i32 {
		let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
		[
			31,
			if leap { 29 } else { 28 },
			31,
			30,
			31,
			30,
			31,
			31,
			30,
			31,
			30,
			31,
		][month as usize]
	}

	/// The first date of each season in the year as `MM-DD`, the way `erosion-calendar.tsv` lists them (a winter that
	/// carries over from the year before is not a start).
	fn season_starts_of(calendar: &SeasonCalendar<'_>, year: i32) -> [String; 4] {
		let mut first: [Option<String>; 4] = [None, None, None, None];
		for month in 0..12u32 {
			for day in 1..=days_in_month(year, month) {
				let slot = match calendar.season_on(GameDate { year, month, day }).season {
					Season::Spring => 0,
					Season::Summer => 1,
					Season::Autumn => 2,
					Season::Winter if first[2].is_some() => 3,
					Season::Winter => continue,
				};
				first[slot].get_or_insert(format!("{:02}-{day:02}", month + 1));
			}
		}
		first.map(|date| date.expect("every season starts in the year"))
	}

	#[test]
	fn the_seasons_of_every_year_match_the_spec_calendar_table() {
		let tables = tables();
		let calendar = SeasonCalendar::new(&tables.season_noise, DEFAULT_TEMPERATURE_SETTING);
		let mut years = 0;
		for line in CALENDAR_TSV
			.lines()
			.filter(|line| !line.starts_with('#'))
			.skip(1)
		{
			let fields: Vec<&str> = line.split('\t').collect();
			let year: i32 = fields[0].parse().unwrap();
			assert_eq!(
				season_starts_of(&calendar, year).to_vec(),
				fields[1..],
				"{year}"
			);
			years += 1;
		}
		assert_eq!(years, 91);
	}

	#[test]
	fn a_colder_setting_gives_a_longer_winter() {
		let tables = tables();
		let cold = SeasonCalendar::new(&tables.season_noise, 1);
		let warm = SeasonCalendar::new(&tables.season_noise, 5);
		let winter_length = |calendar: &SeasonCalendar<'_>| {
			(0..12u32)
				.map(|month| on(calendar, 1993, month, 1))
				.find(|date| date.season == Season::Winter)
				.map(|date| date.length)
				.unwrap()
		};
		assert!(winter_length(&cold) > winter_length(&warm));
	}

	#[test]
	fn an_unknown_temperature_setting_counts_as_the_default() {
		let tables = tables();
		let default = SeasonCalendar::new(&tables.season_noise, DEFAULT_TEMPERATURE_SETTING);
		for setting in [0, 6, 255] {
			let other = SeasonCalendar::new(&tables.season_noise, setting);
			assert_eq!(on(&other, 1993, 6, 8), on(&default, 1993, 6, 8));
		}
	}

	#[test]
	fn far_away_years_and_odd_days_do_not_fail() {
		let tables = tables();
		let calendar = SeasonCalendar::new(&tables.season_noise, DEFAULT_TEMPERATURE_SETTING);
		for year in [-4000, 0, 1, 1900, 2060, 2500, 90_000] {
			let date = on(&calendar, year, 5, 15);
			assert!(date.length > 0, "{year}");
		}
		let _ = on(&calendar, 1993, 11, 400);
		let _ = on(&calendar, 1993, 30, -400);
	}
}
