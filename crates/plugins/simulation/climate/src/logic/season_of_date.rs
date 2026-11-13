//! Which season a date is in, how far into it and how long it is (spec erosion R40 to R44), from the erosion calendar over the season noise.

use std::sync::OnceLock;

use pz_core::CalendarDate;
use pz_erosion::calendar::{GameDate, SeasonCalendar};
use pz_erosion::tables::SpecTables;

/// The season of a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeasonPlace {
	/// The season's number: 1 spring, 2 summer, 4 autumn, 5 winter (R40).
	pub id: u8,
	/// The days from the season's first date to the date (R44).
	pub day: i32,
	/// The days from the season's first date to the next season's (R44).
	pub length: i32,
}

/// The built-in erosion tables, made once; `None` when they cannot be read.
fn tables() -> Option<&'static SpecTables> {
	static TABLES: OnceLock<Option<SpecTables>> = OnceLock::new();
	TABLES.get_or_init(|| SpecTables::built_in().ok()).as_ref()
}

/// The season of the day `offset_days` after `date` under a `Temperature` setting 1 to 5.
pub fn season_on(
	date: CalendarDate,
	offset_days: i32,
	temperature_setting: u8,
) -> Option<SeasonPlace> {
	let tables = tables()?;
	let calendar = SeasonCalendar::new(&tables.season_noise, temperature_setting);
	let game_date = GameDate {
		year: date.year,
		month: u32::try_from(date.month).ok()?,
		day: date.day + offset_days,
	};
	let place = calendar.season_on(game_date);
	Some(SeasonPlace { id: place.season.id(), day: place.day, length: place.length })
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_stock_start_is_the_86th_day_of_a_142_day_summer() {
		let start = CalendarDate { year: 1993, month: 6, day: 8 };
		let place = season_on(start, 0, 3).expect("the tables");
		assert_eq!((place.id, place.day, place.length), (2, 86, 142));
	}
}
