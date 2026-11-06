//! Basement placement and the access stamps in the world builder (step W6, `docs/design/world.md` section 5; spec
//! `spec/data/map-extras.md` B6 to B9). Expected values come from the oracle run E51 (seed `pzr`) and the spec, not from the
//! code under test. Every test is skipped, with a message, when the install or the run is not on this machine.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{e51_folder, erosion_off, install, lists, world};
use pz_data_maps::basements::read_saved_basements;
use pz_probe_kit::config::repo_root;
use pz_world::{
	BasementPlan, BasementSource, ErosionSetup, Placement, SquareArea, SquarePos, WorldLoad,
	WorldView,
};

const MAP_SETTING: &str = "Muldraugh, KY";
const SEED: &str = "pzr";

/// E51: the basement of house_a, its origin and lowest level (map-extras B6, the roadmap entry of the run) and its size.
const HOUSE_BASEMENT: Placement = Placement {
	x: 10_691,
	y: 9_378,
	z: -1,
	width: 9,
	height: 7,
	name: String::new(),
};
const HOUSE_BASEMENT_NAME: &str = "lot_basement_house_40";
/// The access stamp of that basement: the stairs row, y 9378 and x 10694 to 10698, at ground level.
const STAIRS_ROW: [(i32, i32); 5] = [
	(10_694, 9_378),
	(10_695, 9_378),
	(10_696, 9_378),
	(10_697, 9_378),
	(10_698, 9_378),
];
const STAIRS_ROW_NAME: &str = "ba_exterior_west_northside_02";
/// Every seed gives this many placements (B6g, E51).
const PLACEMENTS_PER_WORLD: usize = 785;
/// Another seed text: the one of the golden `ero-e4` screenshot run.
const OTHER_SEED: &str = "other";
/// The saved placement files of 55 worlds of the original with different seeds, and their seed texts.
const SAVED_WORLDS_FOLDER: &str = ".local/golden/basement_saves";

fn plan() -> Option<BasementPlan> {
	Some(BasementPlan::load(&install()?, MAP_SETTING).expect("the plan loads"))
}

/// Does the stamp's box (widened one square east and south, as chunk stamping reaches) cover the square?
fn covers(placement: &Placement, (x, y): (i32, i32)) -> bool {
	(placement.x..placement.x + placement.width + 1).contains(&x)
		&& (placement.y..placement.y + placement.height + 1).contains(&y)
}

#[test]
fn the_golden_seed_places_the_house_basement_and_its_access_stamp() {
	let Some(plan) = plan() else { return };
	let golden = plan.place(SEED);
	assert_eq!(golden.len(), PLACEMENTS_PER_WORLD);
	let house = Placement {
		name: HOUSE_BASEMENT_NAME.to_owned(),
		..HOUSE_BASEMENT
	};
	assert!(golden.contains(&house), "the basement of house_a");
	let stairs = golden
		.iter()
		.find(|p| p.name == STAIRS_ROW_NAME && (p.x, p.y) == (10_694, 9_378))
		.expect("its access stamp");
	assert_eq!((stairs.z, stairs.width, stairs.height), (0, 5, 1));
}

#[test]
fn another_seed_places_as_many_stamps_but_not_the_same_ones() {
	let Some(plan) = plan() else { return };
	let (golden, other) = (plan.place(SEED), plan.place(OTHER_SEED));
	assert_eq!(
		other.len(),
		PLACEMENTS_PER_WORLD,
		"every seed places as many (B6g)"
	);
	let different = golden.iter().filter(|p| !other.contains(p)).count();
	assert!(different > 100, "only {different} placements differ");
}

/// B6: the 55 saved worlds of the original, each drawn again from its seed text, equal their files; and every one of them
/// holds the basement of house_a, because the one place it can go offers a single stamp (so the stairs row exists in every seed).
#[test]
fn every_saved_world_of_the_original_equals_the_draw_from_its_seed_text() {
	let (Some(plan), folder) = (plan(), repo_root().join(SAVED_WORLDS_FOLDER)) else {
		return;
	};
	let Ok(seeds) = std::fs::read_to_string(folder.join("seeds.jsonl")) else {
		eprintln!("skipped: no saved worlds at {}", folder.display());
		return;
	};
	let house = Placement {
		name: HOUSE_BASEMENT_NAME.to_owned(),
		..HOUSE_BASEMENT
	};
	let mut checked = 0;
	for entry in seeds.lines().filter(|l| !l.trim().is_empty()) {
		let entry: serde_json::Value = serde_json::from_str(entry).expect("a JSON line");
		let (run, seed) = (
			entry["run"].as_str().unwrap(),
			entry["seed"].as_str().unwrap(),
		);
		let bytes = std::fs::read(folder.join(format!("{run}.bin"))).expect("the saved file");
		let saved = read_saved_basements(&bytes).expect("the file reads");
		assert_eq!(
			plan.place(seed),
			saved.placements,
			"world {run}, seed {seed}"
		);
		assert!(
			saved.placements.contains(&house),
			"world {run} has the house basement"
		);
		checked += 1;
	}
	assert_eq!(checked, 55);
}

#[test]
fn placement_is_the_same_every_time_and_equals_the_saved_file_of_the_oracle_run() {
	let (Some(plan), Some(run)) = (plan(), e51_folder()) else {
		return;
	};
	assert_eq!(plan.place(SEED), plan.place(SEED));
	let saved = std::fs::read(run.join("map_basements.bin")).expect("the saved placement file");
	let saved = read_saved_basements(&saved).expect("the file reads");
	assert_eq!(saved.placements.len(), PLACEMENTS_PER_WORLD);
	assert_eq!(plan.place(SEED), saved.placements);
}

/// The squares of the stairs row at ground level.
fn row_lists(world: &pz_world::WorldMap) -> Vec<(SquarePos, Vec<Vec<String>>)> {
	let area = SquareArea {
		low: (10_694, 9_378),
		high: (10_699, 9_379),
	};
	lists(world, area)
		.into_iter()
		.filter(|(at, _)| at.z == 0)
		.collect()
}

fn made(world: &mut pz_world::WorldMap, area: SquareArea) {
	world.ensure_area(area);
}

const HOUSE_AREA: SquareArea = SquareArea {
	low: (10_688, 9_376),
	high: (10_704, 9_392),
};

#[test]
fn the_stairs_row_holds_the_stamp_objects_the_oracle_has_and_the_plain_map_does_not() {
	let Some(install) = install() else { return };
	let mut with_stamp = world(
		install.clone(),
		erosion_off(),
		SEED,
		BasementSource::FromSeed,
	);
	let mut other_seed = world(
		install.clone(),
		erosion_off(),
		OTHER_SEED,
		BasementSource::FromSeed,
	);
	let mut plain = world(install, erosion_off(), SEED, BasementSource::Off);
	for world in [&mut with_stamp, &mut other_seed, &mut plain] {
		made(world, HOUSE_AREA);
	}
	let (stamped, before) = (row_lists(&with_stamp), row_lists(&plain));
	assert_eq!(stamped.len(), 5, "the five squares of the row exist");
	assert_ne!(stamped, before, "the stamp changed the row");
	// The one place it can go offers a single stamp, so every seed has the row (all 55 saved worlds of the original do).
	assert_eq!(row_lists(&other_seed), stamped);
	if let Some(run) = e51_folder() {
		assert_eq!(
			stamped,
			golden_row(&run),
			"the objects the oracle has on the row"
		);
	}
}

/// The row's squares in the oracle dump, as lists of shown sprite and attached sprites.
fn golden_row(run: &std::path::Path) -> Vec<(SquarePos, Vec<Vec<String>>)> {
	let text = std::fs::read_to_string(run.join("snapshots.jsonl")).expect("the dump");
	let mut found: BTreeMap<SquarePos, Vec<Vec<String>>> = BTreeMap::new();
	for line in text.lines().filter(|l| l.contains("\"kind\":\"square\"")) {
		let square: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
		let at = SquarePos::new(
			square["x"].as_i64().unwrap() as i32,
			square["y"].as_i64().unwrap() as i32,
			square["z"].as_i64().unwrap() as i32,
		);
		if at.z == 0 && at.y == 9_378 && STAIRS_ROW.iter().any(|&(x, _)| x == at.x) {
			let objects = square["objects"].as_array().unwrap().iter().map(|o| {
				let mut names = vec![o["s"].as_str().unwrap().to_owned()];
				names.extend(
					o["a"]
						.as_array()
						.into_iter()
						.flatten()
						.map(|a| a.as_str().unwrap().to_owned()),
				);
				names
			});
			found.insert(at, objects.collect());
		}
	}
	found.into_iter().collect()
}

#[test]
fn the_basement_room_and_building_exist_with_placement_and_not_without() {
	let Some(install) = install() else { return };
	let inside = SquarePos::new(10_695, 9_380, -1);
	let with_basement = world(
		install.clone(),
		erosion_off(),
		SEED,
		BasementSource::FromSeed,
	);
	let without = world(install, erosion_off(), SEED, BasementSource::Off);
	let room = with_basement.room_at(inside).expect("a basement room");
	let building = with_basement.building_at(inside).expect("its building");
	let bounds = with_basement.building(building).bounds;
	assert!(with_basement.building(building).basement);
	assert_eq!(
		(bounds.x, bounds.y, bounds.x2, bounds.y2),
		(10_691, 9_378, 10_700, 9_385),
		"the golden dump's building"
	);
	assert_eq!(
		with_basement.building_of_room(pz_world::RoomId(room.id)),
		Some(building)
	);
	assert!(without.room_at(inside).is_none());
	assert!(without.building_at(inside).is_none());
}

/// The stock client's cut-away listing for seed `pzr` (run `cut-g5a`, scene `r_cut_a_1`) gives the living room square
/// (10692, 9383, 0) the building rectangle x 10692, y 9378, 8 wide and 9 high: the access stamp joined the house and grew it
/// one row north (B7c). The world without placement has the rectangle 10692, 9379, 8, 8.
#[test]
fn the_house_the_access_stamp_joined_has_the_rectangle_the_stock_client_reports() {
	let Some(install) = install() else { return };
	let square = SquarePos::new(10_692, 9_383, 0);
	let rectangle = |world: &pz_world::WorldMap| {
		let building = world
			.building_at(square)
			.expect("the room is in a building");
		let b = world.building(building).bounds;
		(b.x, b.y, b.x2 - b.x, b.y2 - b.y)
	};
	let placed = world(
		install.clone(),
		erosion_off(),
		SEED,
		BasementSource::FromSeed,
	);
	let plain = world(install, erosion_off(), SEED, BasementSource::Off);
	assert_eq!(
		placed.room_at(square).map(|room| room.name.as_str()),
		Some("livingroom")
	);
	assert_eq!(rectangle(&placed), (10_692, 9_378, 8, 9));
	assert_eq!(rectangle(&plain), (10_692, 9_379, 8, 8));
}

/// How many squares of the area differ from the world without placement, and which of them lie outside every stamp box.
fn changes_against_plain(
	install: &std::path::Path,
	plan: &BasementPlan,
	seed: &str,
	area: SquareArea,
) -> (usize, Vec<SquarePos>) {
	let mut stamped = world(
		install.to_owned(),
		erosion_off(),
		seed,
		BasementSource::FromSeed,
	);
	let mut plain = world(install.to_owned(), erosion_off(), seed, BasementSource::Off);
	made(&mut stamped, area);
	made(&mut plain, area);
	let before: BTreeMap<_, _> = lists(&plain, area).into_iter().collect();
	let after: BTreeMap<_, _> = lists(&stamped, area).into_iter().collect();
	let placements = plan.place(seed);
	let positions: BTreeSet<_> = before.keys().chain(after.keys()).copied().collect();
	let (mut changed, mut outside) = (0, Vec::new());
	for at in positions {
		if before.get(&at) != after.get(&at) {
			changed += 1;
			if !placements.iter().any(|p| covers(p, (at.x, at.y))) {
				outside.push(at);
			}
		}
	}
	(changed, outside)
}

#[test]
fn only_squares_inside_a_stamp_box_differ_from_the_world_without_placement_for_either_seed() {
	let (Some(install), Some(plan)) = (install(), plan()) else {
		return;
	};
	// Around the first stamp that the golden seed places and the other seed does not.
	let other = plan.place(OTHER_SEED);
	let own = plan.place(SEED);
	let only_golden = own
		.iter()
		.find(|p| !other.contains(p))
		.expect("the seeds differ");
	let area = SquareArea {
		low: (only_golden.x - 48, only_golden.y - 48),
		high: (only_golden.x + 80, only_golden.y + 80),
	};
	let mut per_seed = Vec::new();
	for seed in [SEED, OTHER_SEED] {
		let (changed, outside) = changes_against_plain(&install, &plan, seed, area);
		assert!(
			outside.is_empty(),
			"seed {seed}: squares changed outside every stamp box: {outside:?}"
		);
		per_seed.push(changed);
	}
	assert!(
		per_seed.iter().all(|&changed| changed > 0),
		"stamps changed squares: {per_seed:?}"
	);
	let mut first = world(
		install.clone(),
		erosion_off(),
		SEED,
		BasementSource::FromSeed,
	);
	let mut second = world(install, erosion_off(), OTHER_SEED, BasementSource::FromSeed);
	made(&mut first, area);
	made(&mut second, area);
	assert_ne!(
		lists(&first, area),
		lists(&second, area),
		"the seeds make different squares here"
	);
}

#[test]
fn a_world_built_from_the_saved_placement_file_equals_the_world_drawn_from_the_seed() {
	let (Some(install), Some(run)) = (install(), e51_folder()) else {
		return;
	};
	let saved = BasementSource::SavedFile(run.join("map_basements.bin"));
	let mut from_file = world(install.clone(), erosion_off(), "not the seed", saved);
	let mut drawn = world(install, erosion_off(), SEED, BasementSource::FromSeed);
	assert_eq!(
		from_file.basements().placements(),
		drawn.basements().placements()
	);
	assert_eq!(
		from_file.basements().buildings(),
		drawn.basements().buildings()
	);
	made(&mut from_file, HOUSE_AREA);
	made(&mut drawn, HOUSE_AREA);
	assert_eq!(lists(&from_file, HOUSE_AREA), lists(&drawn, HOUSE_AREA));
	let ids = |world: &pz_world::WorldMap| -> Vec<i64> {
		world
			.listed_buildings()
			.map(|b| world.building(b).id)
			.collect()
	};
	assert_eq!(ids(&from_file), ids(&drawn));
}

#[test]
fn two_builds_of_one_recipe_are_equal() {
	let Some(install) = install() else { return };
	let mut first = world(
		install.clone(),
		ErosionSetup::default_in(&repo_root()),
		SEED,
		BasementSource::FromSeed,
	);
	let mut second = world(
		install,
		ErosionSetup::default_in(&repo_root()),
		SEED,
		BasementSource::FromSeed,
	);
	assert_eq!(
		first.basements().placements(),
		second.basements().placements()
	);
	let ids = |world: &pz_world::WorldMap| -> Vec<(i64, usize)> {
		world
			.listed_buildings()
			.map(|b| (world.building(b).id, world.rooms_of_building(b).count()))
			.collect()
	};
	assert_eq!(ids(&first), ids(&second));
	made(&mut first, HOUSE_AREA);
	made(&mut second, HOUSE_AREA);
	let (a, b) = (lists(&first, HOUSE_AREA), lists(&second, HOUSE_AREA));
	assert!(a.len() > 100);
	assert_eq!(a, b);
}
