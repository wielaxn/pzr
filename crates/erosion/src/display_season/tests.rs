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
	let spring = |day, magic| display_season(Category::Grass, &on(Season::Spring, day, 63), magic);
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
