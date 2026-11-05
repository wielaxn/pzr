//! Which season's picture a square shows (spec `spec/data/erosion.md`, R30, R31). Each category has a table of
//! display seasons by season; some entries are split in two halves of the season, and the square's magic number
//! decides when within the season the picture changes.
//!
//! Display seasons: 0 winter bare (trees, bushes, plants), 1 spring, 2 early summer, 3 late summer (grass), 4 autumn,
//! 5 winter (grass).

use crate::category::Category;
use crate::season::{Season, SeasonOnDate};

/// What a category shows in one season: one display season, or one for the first half and one for the second.
#[derive(Clone, Copy)]
enum Entry {
	Whole(u8),
	Split(u8, u8),
}

/// R30: the display season table.
fn entry(category: Category, season: Season) -> Entry {
	use Entry::{Split, Whole};
	match (category, season) {
		(Category::Grass, Season::Winter) => Whole(5),
		(Category::Grass, Season::Spring) => Whole(1),
		(Category::Grass, Season::Summer) => Split(2, 3),
		(Category::Grass, Season::Autumn) => Split(4, 5),
		(Category::Tree, Season::Winter) => Whole(0),
		(Category::Tree, Season::Spring) => Whole(1),
		(Category::Tree, Season::Summer) => Split(2, 3),
		(Category::Tree, Season::Autumn) => Split(4, 0),
		(Category::Bush | Category::Plant, Season::Winter) => Whole(0),
		(Category::Bush | Category::Plant, Season::Spring) => Whole(1),
		(Category::Bush | Category::Plant, Season::Summer) => Split(2, 2),
		(Category::Bush | Category::Plant, Season::Autumn) => Split(4, 0),
	}
}

/// The display season the entry shows when its own part of the season has not begun: the last picture of the entry.
fn last_of(entry: Entry) -> u8 {
	match entry {
		Entry::Whole(display) | Entry::Split(_, display) => display,
	}
}

/// R30: the display season of the category on this date, for a square with this magic number (32-bit floats).
pub fn display_season(category: Category, date: &SeasonOnDate, magic: f32) -> u8 {
	let day = date.day as f32;
	let length = date.length as f32;
	let half = length / 2.0;
	match entry(category, date.season) {
		Entry::Split(_, second) if day >= half + half * magic => second,
		Entry::Split(first, _) if day >= half * magic => first,
		Entry::Whole(display) if day >= length * magic => display,
		_ => last_of(entry(category, date.season.previous())),
	}
}

/// R31: the lowest display season a grass floor allows. `floor` is the floor's picture name.
pub fn grass_floor_limit(floor: &str) -> u8 {
	const FLOOR_PREFIX: &str = "blends_natural_01_";
	const ROW_WIDTH: u32 = 8;
	const LIMITED_ROW_SMALL: u32 = 4;
	const LIMITED_ROW_LARGE: u32 = 6;
	const FIRST_LIMITED_COLUMN_AFTER_ZERO: u32 = 5;
	let Some(number) = floor
		.strip_prefix(FLOOR_PREFIX)
		.and_then(|digits| digits.parse::<u32>().ok())
	else {
		return 0;
	};
	let (row, column) = (number / ROW_WIDTH, number % ROW_WIDTH);
	if column != 0 && column < FIRST_LIMITED_COLUMN_AFTER_ZERO {
		return 0;
	}
	match row {
		LIMITED_ROW_SMALL => 3,
		LIMITED_ROW_LARGE => 4,
		_ => 0,
	}
}

#[cfg(test)]
mod tests;
