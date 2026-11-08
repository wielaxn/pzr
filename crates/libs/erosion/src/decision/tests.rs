use super::*;

fn tables() -> SpecTables {
	SpecTables::built_in().expect("the spec tables parse")
}

fn names(list: &[&str]) -> Vec<String> {
	list.iter().map(|name| (*name).to_owned()).collect()
}

fn decide_for(
	objects: &[&str],
	exterior: bool,
	holds_wall: bool,
	noise_value: i32,
	soil: u8,
	draw: u8,
) -> Option<Decision> {
	let objects = names(objects);
	let square = SquareInput {
		x: 0,
		y: 0,
		objects: &objects,
		exterior,
		holds_wall,
	};
	let numbers = SquareNumbers {
		noise_value,
		soil,
		draw,
	};
	decide(&tables(), &square, &numbers)
}

const FLOOR: &str = "blends_natural_01_38";

fn plain(noise_value: i32, soil: u8, draw: u8) -> Option<Decision> {
	decide_for(&[FLOOR], true, false, noise_value, soil, draw)
}

fn record_of(decision: Option<Decision>) -> Record {
	decision.expect("the square gets a record").record
}

// ---- which squares take part (R10, R11) ----

#[test]
fn only_exterior_squares_with_a_natural_floor_take_part() {
	assert!(plain(64, 0, 10).is_some());
	assert_eq!(decide_for(&[FLOOR], false, false, 64, 0, 10), None);
	assert_eq!(
		decide_for(&["blends_natural_02_3"], true, false, 64, 0, 10),
		None
	);
	assert_eq!(
		decide_for(&["blends_street_01_80"], true, false, 64, 0, 10),
		None
	);
	assert_eq!(decide_for(&[], true, false, 64, 0, 10), None);
}

// ---- new growth (R20, R21) ----

#[test]
fn a_new_tree_starts_where_the_draw_is_below_the_chance() {
	// Noise 64 has a tree chance of 16 percent. Soil 0 tree list has 11 entries; draw 10 picks slot 1 (kind 3).
	let record = record_of(plain(64, 0, 10));
	assert_eq!(
		record,
		Record {
			category: Category::Tree,
			kind: 3,
			first_appearance: 66,
			last_step: 1,
			step_reached: 0,
		}
	);
}

#[test]
fn the_draw_must_be_below_the_chance_not_equal_to_it() {
	assert_eq!(record_of(plain(64, 0, 15)).category, Category::Tree);
	// Draw 16 scales to 16 of 101, which is not below the chance of 16: the tree is not started.
	assert_ne!(
		plain(64, 0, 16).map(|d| d.record.category),
		Some(Category::Tree)
	);
}

#[test]
fn a_tree_grows_more_steps_at_higher_noise_values() {
	let last_step = |noise| record_of(plain(noise, 0, 0)).last_step;
	assert_eq!(last_step(54), 1);
	assert_eq!(last_step(66), 1);
	assert_eq!(last_step(67), 2);
	assert_eq!(last_step(83), 2);
	assert_eq!(last_step(84), 3);
}

#[test]
fn trees_appear_later_where_the_noise_is_lower() {
	assert_eq!(record_of(plain(90, 0, 0)).first_appearance, 40);
	assert_eq!(record_of(plain(55, 0, 0)).first_appearance, 75);
}

#[test]
fn a_bush_starts_when_the_tree_does_not() {
	// Noise 49: tree chance 0, bush chance 3, plant chance 7.
	let bush = record_of(plain(49, 0, 2));
	assert_eq!(
		(bush.category, bush.last_step, bush.first_appearance),
		(Category::Bush, 0, 51)
	);
	let bush_at_sixty = record_of(plain(60, 0, 1));
	assert_eq!(
		(bush_at_sixty.category, bush_at_sixty.last_step),
		(Category::Tree, 1),
		"a tree is tried before a bush"
	);
}

#[test]
fn a_plant_starts_when_neither_tree_nor_bush_does() {
	let plant = record_of(plain(49, 0, 5));
	assert_eq!(
		(plant.category, plant.last_step, plant.first_appearance),
		(Category::Plant, 0, 51)
	);
	assert_eq!(
		plain(49, 0, 8),
		None,
		"draw 8 is above every chance at noise 49"
	);
}

#[test]
fn nothing_starts_at_a_noise_value_without_chance() {
	for draw in [0, 50, 99] {
		assert_eq!(plain(10, 0, draw), None);
		assert_eq!(plain(100, 0, draw), None, "outside the table");
	}
}

#[test]
fn the_kind_comes_from_the_soil_list_slot_of_the_draw() {
	// Soil 0 tree list (kind numbers): 1, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4.
	assert_eq!(record_of(plain(90, 0, 0)).kind, 1);
	assert_eq!(record_of(plain(90, 0, 10)).kind, 3);
	assert_eq!(record_of(plain(90, 0, 40)).kind, 4);
}

#[test]
fn a_wall_square_may_hold_one_more_object_and_still_grow() {
	let growth = |objects: &[&str], wall| {
		decide_for(objects, true, wall, 64, 0, 10).map(|d| d.record.category)
	};
	assert_eq!(
		growth(&[FLOOR, "fencing_01_20"], true),
		Some(Category::Tree)
	);
	assert_eq!(growth(&[FLOOR, "furniture_01_1"], false), None);
	assert_eq!(
		growth(&[FLOOR, "fencing_01_20", "furniture_01_1"], true),
		None
	);
}

// ---- tree re-dress (R14) ----

#[test]
fn a_jumbo_stand_in_stays_in_place_as_a_tree_of_the_soil_list() {
	let low = decide_for(&[FLOOR, "jumbo_tree_01_3"], true, false, 40, 0, 10).unwrap();
	assert_eq!(low.in_place, Some(1));
	assert!(low.removed.is_empty());
	assert_eq!(
		(
			low.record.kind,
			low.record.last_step,
			low.record.step_reached
		),
		(3, 4, 4)
	);
	assert_eq!(low.record.first_appearance, 0);
	let high = decide_for(&[FLOOR, "jumbo_tree_01_3"], true, false, 51, 0, 10).unwrap();
	assert_eq!((high.record.last_step, high.record.step_reached), (5, 5));
}

#[test]
fn a_small_stand_in_gets_two_or_three_steps() {
	let steps = |noise| {
		record_of(decide_for(
			&[FLOOR, "vegetation_trees_01_7"],
			true,
			false,
			noise,
			0,
			0,
		))
		.last_step
	};
	assert_eq!((steps(50), steps(51)), (2, 3));
}

#[test]
fn a_finished_tree_of_the_map_is_replaced_by_a_new_object() {
	let decision = decide_for(&[FLOOR, "e_dogwood_1_2"], true, false, 40, 0, 0).unwrap();
	assert_eq!(decision.removed, vec![1]);
	assert_eq!(decision.in_place, None);
	assert_eq!(
		(
			decision.record.kind,
			decision.record.last_step,
			decision.record.step_reached
		),
		(5, 3, 3)
	);
}

#[test]
fn jumbo_trees_of_the_map_keep_the_step_their_picture_shows() {
	let record = |name| record_of(decide_for(&[FLOOR, name], true, false, 40, 0, 0));
	let even = record("e_redmapleJUMBO_1_2");
	assert_eq!((even.kind, even.last_step, even.step_reached), (9, 5, 4));
	let odd = record("e_redmapleJUMBO_1_3");
	assert_eq!((odd.last_step, odd.step_reached), (5, 5));
	let extra_large = record("e_redmapleJUMBOXL_1_0");
	assert_eq!((extra_large.last_step, extra_large.step_reached), (6, 6));
	let extra_extra_large = record("e_redmapleJUMBOXXL_1_0");
	assert_eq!(
		(extra_extra_large.last_step, extra_extra_large.step_reached),
		(7, 7)
	);
}

#[test]
fn the_last_tree_object_of_the_square_decides() {
	let decision = decide_for(
		&[FLOOR, "vegetation_trees_01_1", "e_dogwood_1_0"],
		true,
		false,
		40,
		0,
		0,
	)
	.unwrap();
	assert_eq!(decision.removed, vec![2]);
	assert_eq!(decision.record.kind, 5);
}

#[test]
fn a_tree_picture_with_a_missing_or_odd_number_is_not_a_tree() {
	for name in [
		"e_dogwood_1",
		"e_dogwood_1_x",
		"e_unknown_1_2",
		"e_dogwoodJUMBO_2_1",
	] {
		assert_eq!(
			decide_for(&[FLOOR, name], true, false, 40, 0, 0),
			None,
			"{name}"
		);
	}
}

// ---- bush re-dress (R15) ----

#[test]
fn foliage_becomes_a_bush_that_replaces_it() {
	let decision = decide_for(&[FLOOR, "vegetation_foliage_01_2"], true, false, 59, 0, 30).unwrap();
	assert_eq!(decision.removed, vec![1]);
	assert_eq!(decision.record.category, Category::Bush);
	assert_eq!(
		(decision.record.last_step, decision.record.step_reached),
		(0, 0)
	);
	let tall = record_of(decide_for(
		&[FLOOR, "vegetation_foliage_01_2"],
		true,
		false,
		60,
		0,
		30,
	));
	assert_eq!((tall.last_step, tall.step_reached), (1, 1));
}

#[test]
fn a_map_bush_keeps_its_kind_modulo_16_and_is_fully_grown() {
	let record = record_of(decide_for(&[FLOOR, "f_bushes_1_19"], true, false, 40, 0, 0));
	assert_eq!(
		(record.kind, record.last_step, record.step_reached),
		(3, 1, 1)
	);
}

#[test]
fn several_bush_objects_are_all_removed_and_the_lowest_one_decides() {
	let decision = decide_for(
		&[
			FLOOR,
			"f_bushes_1_19",
			"vegetation_foliage_01_1",
			"f_bushes_1_5",
		],
		true,
		false,
		40,
		0,
		0,
	)
	.unwrap();
	assert_eq!(decision.removed, vec![1, 2, 3]);
	assert_eq!(decision.record.kind, 3);
}

#[test]
fn a_tree_stand_in_wins_over_foliage_and_leaves_it_alone() {
	let decision = decide_for(
		&[FLOOR, "vegetation_foliage_01_2", "vegetation_trees_01_3"],
		true,
		false,
		40,
		0,
		0,
	)
	.unwrap();
	assert_eq!(decision.record.category, Category::Tree);
	assert!(decision.removed.is_empty());
}

// ---- plant re-dress (R16) ----

#[test]
fn a_map_plant_picture_gives_the_kind_of_its_block() {
	let kind = |name| record_of(decide_for(&[FLOOR, name], true, false, 40, 0, 0)).kind;
	assert_eq!(kind("d_plants_1_5"), 5);
	assert_eq!(kind("d_plants_1_31"), 7);
	assert_eq!(kind("d_plants_1_35"), 11);
	assert_eq!(kind("d_plants_1_47"), 15);
	assert_eq!(kind("d_plants_1_50"), 18);
}

#[test]
fn ground_cover_gives_a_fixed_or_a_drawn_plant_and_removes_the_ground_cover_below() {
	let fixed = decide_for(
		&[
			FLOOR,
			"vegetation_groundcover_01_3",
			"vegetation_groundcover_01_17",
		],
		true,
		false,
		40,
		0,
		50,
	)
	.unwrap();
	assert_eq!(
		(fixed.record.category, fixed.record.kind),
		(Category::Plant, 21)
	);
	assert_eq!(fixed.removed, vec![1, 2]);
	let drawn = decide_for(
		&[FLOOR, "vegetation_groundcover_01_20"],
		true,
		false,
		40,
		0,
		50,
	)
	.unwrap();
	assert_eq!(drawn.record.kind, 12, "draw 50 picks the middle of 24");
}

#[test]
fn other_ground_cover_pictures_are_not_plants() {
	assert_eq!(
		decide_for(
			&[FLOOR, "vegetation_groundcover_01_3"],
			true,
			false,
			40,
			0,
			50
		),
		None
	);
	assert_eq!(
		decide_for(
			&[FLOOR, "vegetation_groundcover_01_24"],
			true,
			false,
			40,
			0,
			50
		),
		None
	);
}

// ---- grass re-dress (R17) ----

#[test]
fn a_grass_overlay_becomes_grass_of_its_column_and_row() {
	let grass = |name| record_of(decide_for(&[FLOOR, name], true, false, 40, 0, 0));
	// Overlay 26 is picture 52: column 4, row 0.
	assert_eq!(
		(
			grass("blends_grassoverlays_01_26").kind,
			grass("blends_grassoverlays_01_26").step_reached
		),
		(4, 2)
	);
	// Overlay 8 is picture 32: column 0, row 1.
	assert_eq!(
		(
			grass("blends_grassoverlays_01_8").kind,
			grass("blends_grassoverlays_01_8").step_reached
		),
		(0, 1)
	);
	// Overlay 21 is picture 45: column 5, row 2.
	assert_eq!(
		(
			grass("blends_grassoverlays_01_21").kind,
			grass("blends_grassoverlays_01_21").step_reached
		),
		(5, 0)
	);
	// Overlay 22 starts the second block at picture 48.
	assert_eq!(grass("blends_grassoverlays_01_22").kind, 0);
	assert_eq!(grass("e_newgrass_1_52").kind, 4);
	assert_eq!(grass("blends_grassoverlays_01_26").last_step, 2);
}

#[test]
fn grass_overlays_without_a_picture_stay_and_the_scan_goes_on_below() {
	// Overlay 6 is column 6 (no picture); overlay 46 has no grass picture at all.
	let both = decide_for(
		&[
			FLOOR,
			"blends_grassoverlays_01_8",
			"blends_grassoverlays_01_6",
		],
		true,
		false,
		40,
		0,
		0,
	)
	.unwrap();
	assert_eq!(both.in_place, Some(1));
	for name in [
		"blends_grassoverlays_01_6",
		"blends_grassoverlays_01_46",
		"blends_grassoverlays_01_70",
		"blends_grassoverlays_01_x",
	] {
		assert_eq!(
			decide_for(&[FLOOR, name], true, false, 40, 0, 0),
			None,
			"{name}"
		);
	}
}

#[test]
fn only_the_first_overlay_from_the_top_is_used() {
	let decision = decide_for(
		&[
			FLOOR,
			"blends_grassoverlays_01_8",
			"blends_grassoverlays_01_26",
		],
		true,
		false,
		40,
		0,
		0,
	)
	.unwrap();
	assert_eq!(decision.in_place, Some(2));
}

#[test]
fn the_categories_are_tried_in_order_and_the_first_one_that_applies_wins() {
	let decision = decide_for(
		&[
			FLOOR,
			"blends_grassoverlays_01_26",
			"vegetation_foliage_01_2",
		],
		true,
		false,
		40,
		0,
		0,
	)
	.unwrap();
	assert_eq!(decision.record.category, Category::Bush);
	assert_eq!(
		decision.removed,
		vec![2],
		"the grass overlay keeps its map picture"
	);
}

#[test]
fn a_square_with_other_things_on_it_gets_no_new_growth() {
	assert_eq!(
		decide_for(&[FLOOR, "furniture_01_1"], true, false, 90, 0, 0),
		None
	);
}

#[test]
fn odd_sprite_names_and_numbers_never_panic() {
	let odd = [
		"",
		"_",
		"e__",
		"e_dogwood_1_99999999999999999999",
		"d_plants_1_99999999999999999999",
		"d_plants_1_4294967295",
		"vegetation_groundcover_01_-3",
		"blends_grassoverlays_01_4294967295",
		"f_bushes_1_4294967295",
		"vegetation_trees_01_",
		"é_ünïcode_1_3",
		"e_newgrass_1_4294967295",
	];
	for name in odd {
		for noise in [-5, 0, 49, 64, 99, 100, i32::MAX] {
			for draw in [0, 50, 99, 255] {
				let _ = decide_for(&[FLOOR, name], true, false, noise, 0, draw);
				let _ = decide_for(&[FLOOR, name, name], true, true, noise, 11, draw);
				let _ = decide_for(&[FLOOR, name], true, false, noise, 200, draw);
			}
		}
	}
}
