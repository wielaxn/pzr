//! `WorldMap` against the install: building a world, making chunks on request, releasing them, erosion on and off, and the
//! reverse index of rooms and buildings. Skipped, with a message, when the install is not available.

use std::path::PathBuf;

use pz_core::WorldSeed;
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_world::{
	BasementSource, ChunkPos, ErosionSetup, ErosionStatus, ObjectFlags, RoomId, SquareArea,
	SquareFlags, SquarePos, WorldBuilder, WorldLoad, WorldMap, WorldRecipe, WorldView,
};

/// Chunks 1_336 to 1_337 and 1_172 to 1_173 hold the first house of the cut-away scenes (square 10_694, 9_378).
const HOUSE_AREA: SquareArea = SquareArea {
	low: (10_688, 9_376),
	high: (10_704, 9_392),
};
const HOUSE_SQUARE: SquarePos = SquarePos {
	x: 10_694,
	y: 9_378,
	z: 0,
};

/// A kitchen square of that house and its room: the cut-away scenes list this room id and the building rectangle x 10_692,
/// y 9_379, 8 by 8 for it (`cut-g` visibility listings, spec/render/cutaway.md Terms).
const KITCHEN_SQUARE: SquarePos = SquarePos {
	x: 10_692,
	y: 9_383,
	z: 0,
};
const KITCHEN_ROOM_ID: i64 = 10_133_275_255_242_792;
const HOUSE_BUILDING: (i32, i32, i32, i32) = (10_692, 9_379, 8, 8);

fn install() -> Option<PathBuf> {
	match oracle_install() {
		Ok(install) => Some(install),
		Err(reason) => {
			eprintln!("skipped: the install is not available ({reason})");
			None
		}
	}
}

fn world_with(erosion: ErosionSetup, seed: &str) -> Option<WorldMap> {
	let mut recipe = WorldRecipe::new(install()?, erosion);
	recipe.seed = WorldSeed::new(seed);
	// These tests are about the map files; placement has its own tests (tests/basements.rs).
	recipe.basements = BasementSource::Off;
	Some(WorldBuilder::build(recipe).expect("the world builds"))
}

fn default_world() -> Option<WorldMap> {
	world_with(ErosionSetup::default_in(&repo_root()), "pzr")
}

/// The squares of an area as lists of sprite names per object, with attached sprites, for comparing two worlds.
fn lists(world: &WorldMap, area: SquareArea) -> Vec<(SquarePos, Vec<Vec<String>>)> {
	let mut out = Vec::new();
	for chunk in world.loaded_chunks() {
		for z in chunk.levels() {
			for square in chunk.squares(z) {
				let at = square.pos();
				if area.contains(at.x, at.y) {
					let objects = square
						.objects()
						.map(|o| {
							std::iter::once(o.sprite())
								.chain(o.attached().iter().copied())
								.map(|id| world.tiles().name(id).to_owned())
								.collect()
						})
						.collect();
					out.push((at, objects));
				}
			}
		}
	}
	out
}

#[test]
fn a_built_world_has_no_chunks_and_reads_absent_until_asked_to_make_them() {
	let Some(world) = default_world() else { return };
	assert_eq!(world.loaded_chunks().count(), 0);
	assert!(world.square(HOUSE_SQUARE).is_none());
	assert!(!world.is_loaded(HOUSE_SQUARE.chunk()));
	assert_eq!(world.seed().text(), "pzr");
	assert_eq!(world.setup().map_setting, "Muldraugh, KY");
}

#[test]
fn ensure_area_makes_each_chunk_once_in_row_order_and_the_house_square_then_exists() {
	let Some(mut world) = default_world() else {
		return;
	};
	let report = world.ensure_area(HOUSE_AREA);
	assert_eq!(
		report.made,
		[
			(1_336, 1_172),
			(1_337, 1_172),
			(1_336, 1_173),
			(1_337, 1_173)
		]
	);
	assert!(
		world.ensure_area(HOUSE_AREA).made.is_empty(),
		"nothing is made twice"
	);
	let loaded: Vec<ChunkPos> = world.loaded_chunks().map(|c| c.pos()).collect();
	assert_eq!(loaded, report.made);
	let outside = world
		.square(HOUSE_SQUARE)
		.expect("the square north of the house exists");
	assert!(outside.object_count() > 0);
	assert!(
		world.room_at(HOUSE_SQUARE).is_none(),
		"the map files hold no room there"
	);
}

#[test]
fn a_kitchen_square_knows_its_room_and_its_building() {
	let Some(mut world) = default_world() else {
		return;
	};
	world.ensure_area(HOUSE_AREA);
	let square = world
		.square(KITCHEN_SQUARE)
		.expect("the kitchen square exists");
	assert_eq!(square.room(), Some(RoomId(KITCHEN_ROOM_ID)));
	assert_eq!(
		world.room_at(KITCHEN_SQUARE).map(|room| room.id),
		Some(KITCHEN_ROOM_ID)
	);
	let building = world
		.building_at(KITCHEN_SQUARE)
		.expect("the room is in a building");
	let bounds = world.building(building).bounds;
	assert_eq!(
		(
			bounds.x,
			bounds.y,
			bounds.x2 - bounds.x,
			bounds.y2 - bounds.y
		),
		HOUSE_BUILDING
	);
	assert_eq!(
		world.building_of_room(RoomId(KITCHEN_ROOM_ID)),
		Some(building)
	);
}

#[test]
fn two_worlds_of_one_recipe_hold_the_same_lists() {
	let (Some(mut first), Some(mut second)) = (default_world(), default_world()) else {
		return;
	};
	first.ensure_area(HOUSE_AREA);
	second.ensure_area(HOUSE_AREA);
	let (a, b) = (lists(&first, HOUSE_AREA), lists(&second, HOUSE_AREA));
	assert!(a.len() > 100, "the area holds squares");
	assert_eq!(a, b);
}

#[test]
fn without_a_draw_table_erosion_is_off_says_why_and_the_map_objects_stay() {
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	let Some(mut world) = world_with(setup, "pzr") else {
		return;
	};
	assert!(matches!(world.erosion(), ErosionStatus::Unavailable { .. }));
	assert!(
		world.problems()[0].starts_with("erosion is off"),
		"the first problem is the erosion warning"
	);
	assert!(world.erosion_unsupported()[0].starts_with("erosion: no plants"));
	world.ensure_area(HOUSE_AREA);
	let eroded = world
		.loaded_chunks()
		.flat_map(|chunk| chunk.levels().flat_map(move |z| chunk.squares(z)))
		.flat_map(|square| square.objects())
		.filter(|object| object.flags().has(ObjectFlags::FROM_EROSION))
		.count();
	assert_eq!(eroded, 0);
}

#[test]
fn with_the_draw_table_the_ground_gets_erosion_objects() {
	let Some(mut world) = default_world() else {
		return;
	};
	if matches!(world.erosion(), ErosionStatus::Unavailable { .. }) {
		eprintln!("skipped: the erosion draw table is not prepared");
		return;
	}
	world.ensure_area(HOUSE_AREA);
	let eroded = world
		.loaded_chunks()
		.flat_map(|chunk| chunk.squares(0))
		.flat_map(|square| square.objects())
		.filter(|object| object.flags().has(ObjectFlags::FROM_EROSION))
		.count();
	assert!(eroded > 0);
}

#[test]
fn release_drops_only_unreferenced_chunks_and_only_down_to_the_budget() {
	let Some(install) = install() else { return };
	let mut recipe = WorldRecipe::new(install, ErosionSetup::default_in(&repo_root()));
	recipe.max_loaded_chunks = Some(2);
	let mut world = WorldBuilder::build(recipe).expect("the world builds");
	world.ensure_area(HOUSE_AREA);
	assert_eq!(world.loaded_chunks().count(), 4);
	// Keep the chunk of the house square; four chunks are loaded and two may stay.
	let released = world.release_unreferenced(&[SquareArea::around(10_694, 9_378, 0)]);
	assert_eq!(released.released, [(1_337, 1_172), (1_336, 1_173)]);
	let left: Vec<ChunkPos> = world.loaded_chunks().map(|c| c.pos()).collect();
	assert_eq!(left, [(1_336, 1_172), (1_337, 1_173)]);
	assert!(
		world.release_unreferenced(&[]).released.is_empty(),
		"already within the budget"
	);
}

#[test]
fn a_world_without_a_budget_keeps_every_chunk() {
	let Some(mut world) = default_world() else {
		return;
	};
	world.ensure_area(HOUSE_AREA);
	assert!(world.release_unreferenced(&[]).released.is_empty());
	assert_eq!(world.loaded_chunks().count(), 4);
}

#[test]
fn a_room_belongs_to_the_first_building_that_lists_it() {
	let Some(world) = default_world() else { return };
	let mut checked = 0;
	for id in world.listed_buildings().take(2_000) {
		for room in world.rooms_of_building(id) {
			let owner = world
				.building_of_room(RoomId(room.id))
				.expect("every listed room has a building");
			assert!(
				owner <= id,
				"the owner of a room is the first building that lists it"
			);
			assert!(world.rooms_of_building(owner).any(|r| r.id == room.id));
			assert_eq!(world.room(RoomId(room.id)).map(|r| r.id), Some(room.id));
			checked += 1;
		}
	}
	assert!(checked > 1_000, "only {checked} rooms checked");
}

#[test]
fn the_flag_word_and_the_room_of_every_square_equal_what_the_objects_and_the_meta_grid_say() {
	let Some(mut world) = default_world() else {
		return;
	};
	world.ensure_area(HOUSE_AREA);
	let (mut squares, mut with_room) = (0, 0);
	for chunk in world.loaded_chunks() {
		for z in chunk.levels() {
			for square in chunk.squares(z) {
				let worked_out = SquareFlags::of_objects(
					square
						.objects()
						.map(|object| (world.tiles().facts(object.sprite()), object.kind())),
				);
				assert_eq!(square.flags(), worked_out, "flags of {}", square.pos());
				let grid_room = world.room_at(square.pos()).map(|room| RoomId(room.id));
				assert_eq!(square.room(), grid_room, "room of {}", square.pos());
				squares += 1;
				with_room += usize::from(grid_room.is_some());
			}
		}
	}
	assert!(
		squares > 300 && with_room > 30,
		"{squares} squares, {with_room} in a room"
	);
}
