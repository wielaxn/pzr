use super::*;

fn record(category: Category, first_appearance: i32, last_step: u8, step_reached: u8) -> Record {
	Record {
		category,
		kind: 0,
		first_appearance,
		last_step,
		step_reached,
	}
}

#[test]
fn a_record_shows_from_its_first_appearance() {
	let tree = record(Category::Tree, 66, 1, 0);
	assert!(!tree.shows_at(65));
	assert!(tree.shows_at(66));
	assert!(tree.shows_at(500));
}

#[test]
fn a_tree_with_last_step_3_grows_one_step_per_15_clock_units() {
	let tree = record(Category::Tree, 10, 3, 0);
	let steps: Vec<u8> = [10, 24, 25, 39, 40, 54, 55, 70]
		.map(|clock| tree.step_at(clock))
		.into();
	assert_eq!(steps, [0, 0, 1, 1, 2, 2, 3, 3]);
}

#[test]
fn a_bush_with_last_step_1_grows_one_step_per_30_clock_units() {
	let bush = record(Category::Bush, 40, 1, 0);
	assert_eq!(bush.step_at(69), 0);
	assert_eq!(bush.step_at(70), 1);
	assert_eq!(bush.step_at(1_000), 1);
}

#[test]
fn growth_is_over_at_clock_106_for_the_slowest_tree() {
	// Noise value 54: first appearance 76, last step 1, step 1 at 76 + 30.
	let tree = record(Category::Tree, 76, 1, 0);
	assert_eq!(tree.step_at(105), 0);
	assert_eq!(tree.step_at(106), 1);
}

#[test]
fn the_steps_of_the_biggest_trees_split_the_cycle_evenly() {
	let extra_large = record(Category::Tree, 0, 7, 0);
	// Eight steps in 60 units: one per 7.5.
	assert_eq!(extra_large.step_at(14), 1);
	assert_eq!(extra_large.step_at(15), 2);
	assert_eq!(extra_large.step_at(59), 7);
	assert_eq!(extra_large.step_at(60), 7);
}

#[test]
fn a_tree_never_goes_back_below_the_step_it_reached() {
	let tree = record(Category::Tree, 0, 3, 3);
	assert_eq!(tree.step_at(0), 3);
	let stand_in_before_its_time = record(Category::Tree, 50, 3, 2);
	assert_eq!(
		stand_in_before_its_time.step_at(10),
		2,
		"a clock below the first appearance does not lower it"
	);
}

#[test]
fn grass_that_is_not_fully_grown_is_recomputed_from_the_clock() {
	let half_grown = record(Category::Grass, 0, 2, 1);
	assert_eq!(half_grown.step_at(0), 0);
	assert_eq!(half_grown.step_at(19), 0);
	assert_eq!(half_grown.step_at(20), 1);
	assert_eq!(half_grown.step_at(39), 1);
	assert_eq!(half_grown.step_at(40), 2);
	assert_eq!(half_grown.step_at(500), 2);
}

#[test]
fn grass_that_is_fully_grown_stays_so() {
	let grown = record(Category::Grass, 0, 2, 2);
	assert_eq!(grown.step_at(0), 2);
}

#[test]
fn a_plant_has_no_steps() {
	assert_eq!(record(Category::Plant, 60, 0, 0).step_at(100), 0);
}

#[test]
fn a_negative_or_huge_clock_does_not_break_the_steps() {
	let tree = record(Category::Tree, 10, 3, 0);
	assert_eq!(tree.step_at(-100), 0);
	assert_eq!(tree.step_at(i32::MAX / 8), 3);
	assert_eq!(record(Category::Grass, 0, 2, 0).step_at(-5), 0);
}
