//! Which season's picture a square shows (spec `spec/data/erosion.md`, R30, R31). Each category has a table of
//! display seasons by season; some entries are split in two halves of the season, and the square's magic number
//! decides when within the season the picture changes.
//!
//! Display seasons: 0 winter bare (trees, bushes, plants), 1 spring, 2 early summer, 3 late summer (grass), 4 autumn,
//! 5 winter (grass).

use crate::category::Category;
use crate::season::{Season, SeasonOnDate};

/// The display seasons that have pictures of their own for bushes and plants: spring, early summer and autumn.
pub const SPRING_DISPLAY: u8 = 1;
pub const EARLY_SUMMER_DISPLAY: u8 = 2;
pub const AUTUMN_DISPLAY: u8 = 4;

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
mod tests {
	use super::*;

	fn on(season: Season, day: i32, length: i32) -> SeasonOnDate {
		SeasonOnDate {
			season,
			day,
			length,
		}
	}

	#[test]
	fn a_summer_grass_square_is_early_summer_then_late_summer() {
		// Summer of 142 days, magic 0.5: half 71, the halves change at day 35.5 and 106.5.
		let summer = |day| display_season(Category::Grass, &on(Season::Summer, day, 142), 0.5);
		assert_eq!(
			summer(30),
			1,
			"before the first change it still shows spring"
		);
		assert_eq!(summer(35), 1);
		assert_eq!(summer(36), 2);
		assert_eq!(summer(86), 2);
		assert_eq!(summer(106), 2);
		assert_eq!(summer(107), 3);
	}

	#[test]
	fn the_magic_number_moves_the_change_within_the_season() {
		let early = display_season(Category::Grass, &on(Season::Summer, 86, 142), 0.13);
		let late = display_season(Category::Grass, &on(Season::Summer, 86, 142), 0.89);
		assert_eq!((early, late), (3, 2));
	}

	#[test]
	fn an_entry_that_is_not_split_changes_once() {
		let spring =
			|day, magic| display_season(Category::Grass, &on(Season::Spring, day, 63), magic);
		assert_eq!(
			spring(31, 0.5),
			5,
			"before day 31.5 grass still shows winter"
		);
		assert_eq!(spring(32, 0.5), 1);
		assert_eq!(spring(0, 0.0), 1);
	}

	#[test]
	fn before_its_change_a_square_shows_the_end_of_the_season_before() {
		let day_zero = |category, season| display_season(category, &on(season, 0, 60), 0.9);
		assert_eq!(
			day_zero(Category::Tree, Season::Autumn),
			3,
			"autumn after a late summer"
		);
		assert_eq!(
			day_zero(Category::Tree, Season::Winter),
			0,
			"tree leaves fall in the second half of autumn"
		);
		assert_eq!(day_zero(Category::Grass, Season::Winter), 5);
		assert_eq!(day_zero(Category::Bush, Season::Spring), 0);
		assert_eq!(day_zero(Category::Plant, Season::Summer), 1);
	}

	#[test]
	fn trees_bushes_and_plants_lose_their_leaves_in_the_second_half_of_autumn() {
		for category in [Category::Tree, Category::Bush, Category::Plant] {
			let autumn = |day| display_season(category, &on(Season::Autumn, day, 60), 0.5);
			assert_eq!(autumn(20), 4);
			assert_eq!(autumn(50), 0);
		}
		assert_eq!(
			display_season(Category::Grass, &on(Season::Autumn, 50, 60), 0.5),
			5
		);
	}

	#[test]
	fn bushes_and_plants_keep_the_summer_picture_through_the_season() {
		let summer = |day| display_season(Category::Bush, &on(Season::Summer, day, 140), 0.5);
		assert_eq!((summer(40), summer(139)), (2, 2));
	}

	#[test]
	fn the_grass_floor_limit_depends_on_the_floor_tile() {
		let limit = |number: u32| grass_floor_limit(&format!("blends_natural_01_{number}"));
		assert_eq!(limit(32), 3, "row 4, column 0");
		assert_eq!(limit(33), 0, "row 4, column 1");
		assert_eq!(limit(36), 0, "row 4, column 4");
		assert_eq!(limit(37), 3, "row 4, column 5");
		assert_eq!(limit(39), 3, "row 4, column 7");
		assert_eq!(limit(48), 4, "row 6, column 0");
		assert_eq!(limit(53), 4, "row 6, column 5");
		assert_eq!(limit(49), 0, "row 6, column 1");
		assert_eq!(limit(16), 0, "row 2 has no limit");
		assert_eq!(grass_floor_limit("blends_natural_02_32"), 0);
		assert_eq!(grass_floor_limit("blends_natural_01_x"), 0);
		assert_eq!(grass_floor_limit(""), 0);
	}
}
