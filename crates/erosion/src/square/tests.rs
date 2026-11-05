use super::*;
use crate::draw_table::DrawTable;
use crate::plant_pictures::{ErosionSwitches, PlantPictures};
use crate::season::Season;

const FLOOR: &str = "blends_natural_01_38";

fn tables() -> ErosionTables {
	ErosionTables::new(DrawTable::uniform(0)).expect("the spec tables parse")
}

fn summer_day_86() -> SeasonOnDate {
	SeasonOnDate {
		season: Season::Summer,
		day: 86,
		length: 142,
	}
}

fn names(list: &[&str]) -> Vec<String> {
	list.iter().map(|name| (*name).to_owned()).collect()
}

/// The list the way the dumps print it: `picture`, or `picture~name` for an erosion object.
fn shown(eroded: &SquareErosion) -> Vec<String> {
	eroded
		.objects
		.iter()
		.map(|object| match object {
			SquareObject::Map(name) => name.clone(),
			SquareObject::Erosion(made) => format!("{}~{}", made.picture, made.name),
		})
		.collect()
}

fn attached_of(eroded: &SquareErosion, index: usize) -> Vec<String> {
	match &eroded.objects[index] {
		SquareObject::Erosion(made) => made.attached.clone(),
		SquareObject::Map(_) => Vec::new(),
	}
}

struct Setup {
	tables: ErosionTables,
	plants: PlantPictures,
}

impl Setup {
	fn new() -> Setup {
		Setup {
			tables: tables(),
			plants: PlantPictures::new(ErosionSwitches::FAITHFUL),
		}
	}

	fn env(&self, clock: i32, date: SeasonOnDate) -> ErosionEnv<'_> {
		ErosionEnv {
			tables: &self.tables,
			clock,
			date,
		}
	}

	fn visit(
		&mut self,
		objects: &[&str],
		numbers: (i32, u8, u8),
		clock: i32,
		date: SeasonOnDate,
	) -> SquareErosion {
		let objects = names(objects);
		let input = SquareInput {
			x: 10657,
			y: 9344,
			objects: &objects,
			exterior: true,
			holds_wall: false,
		};
		let numbers = SquareNumbers {
			noise_value: numbers.0,
			soil: numbers.1,
			draw: numbers.2,
		};
		let env = ErosionEnv {
			tables: &self.tables,
			clock,
			date,
		};
		SquareErosion::first_visit(&env, &mut self.plants, &input, &numbers)
	}
}

#[test]
fn a_grass_overlay_becomes_grass_in_its_place() {
	let mut setup = Setup::new();
	let eroded = setup.visit(
		&[FLOOR, "blends_grassoverlays_01_26"],
		(38, 7, 13),
		0,
		summer_day_86(),
	);
	assert_eq!(shown(&eroded), [FLOOR, "e_newgrass_1_52~Grass"]);
	let record = eroded.record.unwrap();
	assert_eq!(
		(
			record.category,
			record.kind,
			record.last_step,
			record.first_appearance
		),
		(Category::Grass, 4, 2, 0)
	);
	assert!(attached_of(&eroded, 1).is_empty());
}

#[test]
fn a_square_the_rules_leave_alone_keeps_its_objects() {
	let mut setup = Setup::new();
	let eroded = setup.visit(
		&["blends_street_01_80", "street_curb_1"],
		(50, 0, 0),
		100,
		summer_day_86(),
	);
	assert_eq!(eroded.record, None);
	assert_eq!(shown(&eroded), ["blends_street_01_80", "street_curb_1"]);
}

#[test]
fn new_growth_shows_nothing_until_its_first_appearance() {
	let mut setup = Setup::new();
	// Noise 64, draw 10, soil 0: a tree of kind 3 (Riverbirch) with last step 1, first appearance 66.
	let mut eroded = setup.visit(&[FLOOR], (64, 0, 10), 65, summer_day_86());
	assert_eq!(shown(&eroded), [FLOOR]);
	assert_eq!(eroded.record.unwrap().kind, 3);
	let env = setup.env(66, summer_day_86());
	eroded.revisit(&env, &mut PlantPictures::new(ErosionSwitches::FAITHFUL));
	assert_eq!(shown(&eroded), [FLOOR, "e_riverbirch_1_0~Riverbirch"]);
}

#[test]
fn a_new_tree_grows_a_step_as_the_clock_advances_and_not_without_it() {
	let mut setup = Setup::new();
	let mut eroded = setup.visit(&[FLOOR], (64, 0, 10), 66, summer_day_86());
	let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
	let before = shown(&eroded);
	eroded.revisit(&setup.env(80, summer_day_86()), &mut plants);
	assert_eq!(shown(&eroded), before, "step 1 comes at 66 + 30");
	eroded.revisit(&setup.env(96, summer_day_86()), &mut plants);
	assert_eq!(shown(&eroded)[1], "e_riverbirch_1_1~Riverbirch");
	assert_eq!(eroded.record.unwrap().step_reached, 1);
	let grown = shown(&eroded);
	eroded.revisit(&setup.env(500, summer_day_86()), &mut plants);
	assert_eq!(shown(&eroded), grown, "growth is over");
	assert_eq!(eroded.objects.len(), 2);
}

#[test]
fn a_seasonal_tree_gets_its_leaves_when_the_season_changes() {
	let mut setup = Setup::new();
	let winter = SeasonOnDate {
		season: Season::Winter,
		day: 10,
		length: 90,
	};
	let mut eroded = setup.visit(&[FLOOR, "vegetation_trees_01_4"], (40, 0, 20), 0, winter);
	// Soil 0 trees, draw 20: slot 2 of 11 is kind 3 (Riverbirch, seasonal); last step 2 at noise 40.
	assert_eq!(shown(&eroded)[1], "e_riverbirch_1_2~Riverbirch");
	assert!(attached_of(&eroded, 1).is_empty(), "bare in winter");
	let spring = SeasonOnDate {
		season: Season::Spring,
		day: 40,
		length: 60,
	};
	eroded.revisit(
		&setup.env(0, spring),
		&mut PlantPictures::new(ErosionSwitches::FAITHFUL),
	);
	assert_eq!(attached_of(&eroded, 1), ["e_riverbirch_1_10"]);
	assert_eq!(eroded.objects.len(), 2, "the tree is changed in place");
}

#[test]
fn a_stand_in_keeps_its_place_in_the_list() {
	let mut setup = Setup::new();
	let eroded = setup.visit(
		&[FLOOR, "vegetation_trees_01_3", "blends_grassoverlays_01_5"],
		(60, 0, 0),
		0,
		summer_day_86(),
	);
	let list = shown(&eroded);
	assert!(list[1].contains('~'), "{list:?}");
	assert_eq!(list[2], "blends_grassoverlays_01_5");
}

#[test]
fn a_replaced_map_object_goes_and_the_new_object_is_added_at_the_end() {
	let mut setup = Setup::new();
	let eroded = setup.visit(
		&[
			FLOOR,
			"vegetation_foliage_01_2",
			"blends_grassoverlays_01_5",
		],
		(40, 0, 0),
		0,
		summer_day_86(),
	);
	let list = shown(&eroded);
	assert_eq!(list.len(), 3);
	assert_eq!(
		list[1], "blends_grassoverlays_01_5",
		"the grass overlay keeps its map picture"
	);
	assert!(list[2].contains('~'), "{list:?}");
}

#[test]
fn a_bush_in_bloom_carries_its_flower_picture() {
	let mut setup = Setup::new();
	// Map bush 1 (Ninebark, flowers). Summer day 108 of 142 with magic 0.5 (draw 50) is in the window.
	let date = SeasonOnDate {
		season: Season::Summer,
		day: 108,
		length: 142,
	};
	let eroded = setup.visit(&[FLOOR, "f_bushes_1_1"], (40, 0, 50), 0, date);
	assert_eq!(shown(&eroded)[1], "f_bushes_1_9~Ninebark");
	assert_eq!(attached_of(&eroded, 1), ["f_bushes_1_97", "f_bushes_1_113"]);
}

#[test]
fn plants_placed_in_spring_follow_the_picture_cycle() {
	let mut setup = Setup::new();
	let spring = SeasonOnDate {
		season: Season::Spring,
		day: 60,
		length: 63,
	};
	let pictures: Vec<String> = (0..3)
		.map(|_| shown(&setup.visit(&[FLOOR, "d_plants_1_5"], (40, 0, 0), 0, spring))[1].clone())
		.collect();
	let name = plant_name(5);
	assert_eq!(
		pictures,
		[
			format!("d_plants_1_1~{name}"),
			format!("d_plants_1_3~{name}"),
			format!("d_plants_1_5~{name}")
		]
	);
}

fn plant_name(kind: usize) -> String {
	tables()
		.spec
		.kinds
		.get(Category::Plant, kind)
		.unwrap()
		.name
		.clone()
}

#[test]
fn without_the_quirk_a_plant_square_always_shows_the_same_picture() {
	let mut setup = Setup {
		tables: tables(),
		plants: PlantPictures::new(ErosionSwitches::CLEAN),
	};
	let spring = SeasonOnDate {
		season: Season::Spring,
		day: 60,
		length: 63,
	};
	let first = shown(&setup.visit(&[FLOOR, "d_plants_1_5"], (40, 0, 0), 0, spring));
	for _ in 0..4 {
		assert_eq!(
			shown(&setup.visit(&[FLOOR, "d_plants_1_5"], (40, 0, 0), 0, spring)),
			first
		);
	}
}

#[test]
fn a_plant_in_winter_is_an_object_that_draws_nothing() {
	let mut setup = Setup::new();
	let winter = SeasonOnDate {
		season: Season::Winter,
		day: 10,
		length: 90,
	};
	let eroded = setup.visit(&[FLOOR, "d_plants_1_5"], (40, 0, 0), 0, winter);
	assert_eq!(
		shown(&eroded),
		[FLOOR.to_owned(), format!("~{}", plant_name(5))]
	);
}

#[test]
fn a_plant_asks_the_cycle_once_when_its_season_changes() {
	let mut setup = Setup::new();
	let spring = SeasonOnDate {
		season: Season::Spring,
		day: 60,
		length: 63,
	};
	let mut eroded = setup.visit(&[FLOOR, "d_plants_1_5"], (40, 0, 0), 0, spring);
	assert_eq!(shown(&eroded)[1], format!("d_plants_1_1~{}", plant_name(5)));
	let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
	let autumn = SeasonOnDate {
		season: Season::Autumn,
		day: 5,
		length: 60,
	};
	// Autumn day 5 of 60 with magic 0 (draw 0) shows the first half: display season 4, autumn list.
	eroded.revisit(&setup.env(0, autumn), &mut plants);
	assert_eq!(
		shown(&eroded)[1],
		format!("d_plants_1_8~{}", plant_name(5)),
		"one request answers position 0"
	);
	let again = shown(&eroded);
	eroded.revisit(&setup.env(0, autumn), &mut plants);
	assert_eq!(shown(&eroded), again, "nothing changed, nothing asked");
}

#[test]
fn grass_that_is_half_grown_in_the_map_is_young_at_clock_0_and_grows_with_the_clock() {
	let mut setup = Setup::new();
	// Overlay 8 is picture 32: column 0, row 1 (half grown).
	let mut eroded = setup.visit(
		&[FLOOR, "blends_grassoverlays_01_8"],
		(40, 0, 0),
		0,
		summer_day_86(),
	);
	assert_eq!(eroded.record.unwrap().step_reached, 0);
	let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
	eroded.revisit(&setup.env(45, summer_day_86()), &mut plants);
	assert_eq!(eroded.record.unwrap().step_reached, 2);
}

#[test]
fn a_grass_floor_limits_the_early_season_pictures() {
	let mut setup = Setup::new();
	let spring = SeasonOnDate {
		season: Season::Spring,
		day: 50,
		length: 63,
	};
	let grass = |setup: &mut Setup, floor| {
		shown(&setup.visit(&[floor, "blends_grassoverlays_01_0"], (40, 0, 0), 0, spring))[1].clone()
	};
	// Floor 32 is row 4, column 0: at least display season 3 (block 2). Floor 33 has no limit: spring is block 0.
	assert_eq!(
		grass(&mut setup, "blends_natural_01_32"),
		"e_newgrass_1_48~Grass"
	);
	assert_eq!(
		grass(&mut setup, "blends_natural_01_33"),
		"e_newgrass_1_0~Grass"
	);
}
