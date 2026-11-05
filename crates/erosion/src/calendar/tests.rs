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
