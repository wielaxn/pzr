//! One test per rule of the roof floors (spec `spec/render/cutaway.md` C31) on a world made by hand: a room of 3 by 2 squares at level 0
//! (x 10 to 12, y 10 to 11) with a second room of 2 by 2 beside it (x 13 and 14), and pitched roof pieces on the level above.

use std::collections::HashMap;

use pz_data_tiles::Sprite;

use super::*;
use crate::edit::WorldCommands;
use crate::fake::{FlatObject, FlatWorld};
use crate::tiles::TileCatalog;
use crate::types::Entities;
use crate::view::SquarePos;

const FLOOR: &str = "floor_0";
const SLOPE_GROUP_3: &str = "slope_group3";
const SLOPE_NO_GROUP: &str = "slope_nogroup";
const FLAT_ROOF_GROUP_3: &str = "flat_roof_group3";
const FLAT_FLOOR_GROUP_3: &str = "roofs_flat_group3";
const FLAT_FLOOR_GROUP_3_SECOND: &str = "roofs_flat_group3_second";
const CARPENTRY: &str = "carpentry_02_57";
const INVISIBLE: &str = "invisible_01_0";
const STAIRS: &str = "stairs_0";
const WINDOW: &str = "window_north_0";
const LOW_WALL: &str = "low_wall_north_0";
const PLANT: &str = "plant_0";
const GRASS_OVERLAY: &str = "blends_grassoverlays_01_0";
const RUG: &str = "rug_0";
const SLOPE_GROUP_4: &str = "slope_group4";
const SLOPE_GROUP_99: &str = "slope_group99";
const SOMETHING: &str = "something_0";

fn tile(
	name: &str,
	id: i32,
	object_type: Option<&str>,
	flags: &[&str],
	properties: &[(&str, &str)],
) -> (String, Sprite) {
	let mut sprite = Sprite::for_tile(name, id);
	sprite.object_type = object_type.and_then(pz_data_tiles::object_type_index);
	flags.iter().for_each(|flag| sprite.set_flag(flag));
	for (key, value) in properties {
		sprite.properties.insert((*key).to_owned(), (*value).to_owned());
	}
	(name.to_owned(), sprite)
}

fn catalog() -> TileCatalog {
	let tiles = [
		tile(FLOOR, 1, None, &["solidfloor"], &[]),
		tile(SLOPE_GROUP_3, 2, Some("WestRoofT"), &[], &[("RoofGroup", "3")]),
		tile(SLOPE_NO_GROUP, 3, Some("WestRoofM"), &[], &[]),
		tile(FLAT_ROOF_GROUP_3, 4, Some("WestRoofT"), &["solidfloor"], &[("RoofGroup", "3")]),
		tile(FLAT_FLOOR_GROUP_3, 5, None, &["solidfloor"], &[("RoofGroup", "3")]),
		tile(FLAT_FLOOR_GROUP_3_SECOND, 6, None, &["solidfloor"], &[("RoofGroup", "3")]),
		tile(CARPENTRY, 7, None, &["solidfloor"], &[]),
		tile(INVISIBLE, 8, None, &["solidfloor"], &[]),
		tile(STAIRS, 9, Some("stairsTW"), &[], &[]),
		tile(WINDOW, 10, None, &["windowN"], &[]),
		tile(LOW_WALL, 11, None, &["HoppableN"], &[]),
		tile(PLANT, 12, None, &["vegitation"], &[]),
		tile(GRASS_OVERLAY, 13, None, &[], &[]),
		tile(RUG, 14, None, &[], &[]),
		tile(SLOPE_GROUP_4, 15, Some("WestRoofB"), &[], &[("RoofGroup", "4")]),
		tile(SLOPE_GROUP_99, 16, Some("WestRoofB"), &[], &[("RoofGroup", "99")]),
		tile(SOMETHING, 17, None, &[], &[]),
	];
	TileCatalog::from_definitions(tiles.into_iter().collect::<HashMap<_, _>>())
}

fn put(
	world: FlatWorld,
	at: (i32, i32, i32),
	sprites: &[&str],
) -> FlatWorld {
	let objects: Vec<FlatObject> = sprites.iter().map(|name| FlatObject::plain(name)).collect();
	world.with_square(at, &objects)
}

/// The floors of both rooms and a pitched roof piece of the first group over every square of the first room (x 10 to 12) and the second
/// (x 13 and 14).
fn world_with_roofs_over_both_rooms() -> FlatWorld {
	let mut world = FlatWorld::new(catalog())
		.with_rooms(&[("room_a", 0, vec![[10, 10, 3, 2]]), ("room_b", 0, vec![[13, 10, 2, 2]])]);
	for y in 10..12 {
		for x in 10..15 {
			world = put(world, (x, y, 0), &[FLOOR]);
			world = put(world, (x, y, 1), &[SLOPE_GROUP_3]);
		}
	}
	world
}

fn over(
	x: i32,
	y: i32,
	z: i32,
) -> SquarePos {
	SquarePos::new(x, y, z)
}

fn apply(
	world: &mut FlatWorld,
	plan: &RoofFloorPlan,
) {
	let mut commands = WorldCommands::new();
	plan.edits.iter().for_each(|edit| commands.record(edit.clone()));
	let mut entities = Entities::new();
	let applied = world.editor(&mut entities).apply_all(&mut commands);
	assert!(applied.refused.is_empty(), "{:?}", applied.refused);
}

fn names_at(
	world: &FlatWorld,
	at: (i32, i32, i32),
) -> Vec<String> {
	world
		.square(at.into())
		.map(|square| {
			square.objects().map(|object| world.tiles().name(object.sprite()).to_owned()).collect()
		})
		.unwrap_or_default()
}

fn last_name(
	world: &FlatWorld,
	at: (i32, i32, i32),
) -> Option<String> {
	names_at(world, at).pop()
}

#[test]
fn a_player_over_a_room_with_no_floor_of_his_own_floors_the_squares_above_it() {
	let mut world = world_with_roofs_over_both_rooms();
	let plan = plan_roof_floors(&world, over(11, 10, 1)).expect("the room below is named");
	assert_eq!(plan.floors, 6, "the 3 by 2 room");
	apply(&mut world, &plan);
	for y in 10..12 {
		for x in 10..13 {
			assert_eq!(
				names_at(&world, (x, y, 1)),
				[SLOPE_GROUP_3, FLAT_FLOOR_GROUP_3],
				"({x}, {y})"
			);
		}
	}
	assert_eq!(
		names_at(&world, (13, 10, 1)),
		[SLOPE_GROUP_3],
		"the room beside it waits for a player over it"
	);
}

#[test]
fn nothing_happens_when_the_player_is_on_the_ground_in_a_room_or_on_a_floor() {
	let world = world_with_roofs_over_both_rooms();
	assert!(plan_roof_floors(&world, over(11, 10, 0)).is_none(), "on the ground");
	assert!(plan_roof_floors(&world, over(30, 30, 1)).is_none(), "nothing below");
	let on_a_floor =
		put(world_with_roofs_over_both_rooms(), (11, 10, 1), &[SLOPE_GROUP_3, CARPENTRY]);
	assert!(plan_roof_floors(&on_a_floor, over(11, 10, 1)).is_none(), "on a solid floor");
	let mut in_a_room = world_with_roofs_over_both_rooms();
	for (x, y) in [(10, 10), (11, 10)] {
		in_a_room = put(in_a_room, (x, y, 1), &[SLOPE_GROUP_3]);
	}
	let in_a_room = in_a_room
		.with_rooms(&[("room_a", 0, vec![[10, 10, 3, 2]]), ("upper", 1, vec![[10, 10, 1, 1]])]);
	assert!(
		plan_roof_floors(&in_a_room, over(10, 10, 1)).is_none(),
		"a player in a room of his own level"
	);
}

#[test]
fn a_player_over_a_ceiling_floor_adds_nothing() {
	let world = world_with_roofs_over_both_rooms();
	let world = put(world, (11, 10, 1), &[CARPENTRY]);
	assert!(
		plan_roof_floors(&world, over(11, 10, 2)).is_none(),
		"the floor at level 1 ends the matter: he falls to it"
	);
}

#[test]
fn the_levels_between_the_player_and_the_room_may_be_missing() {
	let world = world_with_roofs_over_both_rooms();
	let plan = plan_roof_floors(&world, over(11, 10, 3))
		.expect("the first existing square below is the room's");
	assert_eq!(plan.room.0, world.room_at(over(11, 10, 0)).expect("the room").id);
}

#[test]
fn a_room_is_fixed_once_and_the_room_beside_it_is_handled_when_a_player_stands_over_it() {
	let mut world = world_with_roofs_over_both_rooms();
	let first = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	apply(&mut world, &first);
	assert!(world.is_roof_fixed(first.room));
	assert!(plan_roof_floors(&world, over(10, 10, 1)).is_none(), "a fixed room does nothing");
	let second = plan_roof_floors(&world, over(13, 10, 1)).expect("the room beside it");
	assert_ne!(second.room, first.room);
	assert_eq!(second.floors, 4);
	apply(&mut world, &second);
	assert_eq!(last_name(&world, (14, 11, 1)).as_deref(), Some(FLAT_FLOOR_GROUP_3));
}

#[test]
fn a_column_with_a_higher_square_gets_its_floor_there() {
	let mut world = world_with_roofs_over_both_rooms();
	world = put(world, (11, 10, 2), &[SLOPE_GROUP_3]);
	let plan = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	apply(&mut world, &plan);
	assert_eq!(names_at(&world, (11, 10, 2)), [SLOPE_GROUP_3, FLAT_FLOOR_GROUP_3]);
	assert_eq!(names_at(&world, (11, 10, 1)), [SLOPE_GROUP_3], "not on the level below it");
}

#[test]
fn nothing_goes_over_a_staircase() {
	let mut world = world_with_roofs_over_both_rooms();
	world = put(world, (12, 11, 0), &[FLOOR, STAIRS]);
	let plan = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	assert_eq!(plan.floors, 5, "the column over the stairs is left out");
	apply(&mut world, &plan);
	assert_eq!(names_at(&world, (12, 11, 1)), [SLOPE_GROUP_3]);
}

#[test]
fn a_room_open_on_the_roof_level_by_a_window_or_a_low_wall_gets_no_floor_there() {
	for opening in [WINDOW, LOW_WALL] {
		let mut world = world_with_roofs_over_both_rooms();
		world = put(world, (11, 9, 1), &[SOMETHING]);
		world = put(world, (11, 10, 1), &[SLOPE_GROUP_3, opening]);
		assert!(
			plan_roof_floors(&world, over(10, 10, 1)).is_some_and(|plan| plan.floors == 0),
			"{opening}: the north edge of the first row holds an opening and both squares exist"
		);
	}
}

#[test]
fn an_opening_above_the_roof_level_also_leaves_the_column_without_a_floor_and_later_candidates_are_not_tried()
 {
	let mut world = world_with_roofs_over_both_rooms();
	world = put(world, (11, 9, 2), &[SOMETHING]);
	world = put(world, (11, 10, 2), &[SOMETHING, WINDOW]);
	let plan = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	assert_eq!(
		plan.floors, 0,
		"the candidates at level 2 come first and the room is open there: level 1 is not tried"
	);
}

#[test]
fn the_floor_follows_the_roof_group_of_the_tile_that_qualified_the_square() {
	let mut world = world_with_roofs_over_both_rooms();
	world = put(world, (10, 10, 1), &[SLOPE_NO_GROUP]);
	world = put(world, (11, 10, 1), &[SLOPE_GROUP_4]);
	world = put(world, (12, 10, 1), &[SLOPE_GROUP_99]);
	let plan = plan_roof_floors(&world, over(10, 11, 1)).expect("the first room");
	apply(&mut world, &plan);
	assert_eq!(last_name(&world, (10, 10, 1)).as_deref(), Some(CARPENTRY), "no group");
	assert_eq!(last_name(&world, (11, 10, 1)).as_deref(), Some(INVISIBLE), "group 4");
	assert_eq!(
		last_name(&world, (12, 10, 1)).as_deref(),
		Some(CARPENTRY),
		"a group outside 1 to 10 counts as none"
	);
	assert_eq!(
		last_name(&world, (10, 11, 1)).as_deref(),
		Some(FLAT_FLOOR_GROUP_3),
		"group 3: the first flat tile that carries it"
	);
}

#[test]
fn a_square_without_a_tile_of_its_own_takes_the_roof_tile_beside_it() {
	let mut world = FlatWorld::new(catalog())
		.with_rooms(&[("room_a", 0, vec![[10, 10, 3, 2]]), ("room_b", 0, vec![[13, 10, 2, 2]])]);
	for y in 10..12 {
		for x in 10..13 {
			world = put(world, (x, y, 0), &[FLOOR]);
		}
	}
	world = put(world, (11, 10, 1), &[SLOPE_GROUP_3]);
	world = put(world, (10, 10, 1), &[SOMETHING]);
	let plan = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	apply(&mut world, &plan);
	assert_eq!(
		last_name(&world, (10, 10, 1)).as_deref(),
		Some(FLAT_FLOOR_GROUP_3),
		"the neighbour's roof tile within three squares"
	);
}

#[test]
fn a_square_that_does_not_exist_beside_a_loaded_one_is_made() {
	let mut world = FlatWorld::new(catalog())
		.with_rooms(&[("room_a", 0, vec![[10, 10, 3, 2]]), ("room_b", 0, vec![[13, 10, 2, 2]])]);
	for y in 10..12 {
		for x in 10..13 {
			world = put(world, (x, y, 0), &[FLOOR]);
		}
	}
	world = put(world, (11, 10, 1), &[SLOPE_GROUP_3]);
	let plan = plan_roof_floors(&world, over(12, 11, 1)).expect("the first room");
	assert!(
		plan.edits
			.iter()
			.any(|edit| matches!(edit, WorldEdit::CreateSquare { pos } if *pos == over(10, 10, 1)))
	);
	apply(&mut world, &plan);
	assert_eq!(names_at(&world, (10, 10, 1)), [FLAT_FLOOR_GROUP_3], "made, with the floor only");
}

#[test]
fn a_flat_roof_piece_on_the_square_above_qualifies_the_square() {
	let mut world = FlatWorld::new(catalog())
		.with_rooms(&[("room_a", 0, vec![[10, 10, 3, 2]]), ("room_b", 0, vec![[13, 10, 2, 2]])]);
	for y in 10..12 {
		for x in 10..13 {
			world = put(world, (x, y, 0), &[FLOOR]);
			world = put(world, (x, y, 1), &[SOMETHING]);
			world = put(world, (x, y, 2), &[FLAT_ROOF_GROUP_3]);
		}
	}
	let plan = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	assert_eq!(plan.floors, 6);
	apply(&mut world, &plan);
	assert_eq!(names_at(&world, (11, 10, 1)), [SOMETHING, FLAT_FLOOR_GROUP_3]);
	assert_eq!(
		names_at(&world, (11, 10, 2)),
		[FLAT_ROOF_GROUP_3],
		"the flat piece above stays as it is"
	);
}

#[test]
fn the_floor_replaces_floors_plants_and_grass_overlays_and_goes_under_a_rug() {
	let mut world = world_with_roofs_over_both_rooms();
	world = put(world, (11, 10, 1), &[GRASS_OVERLAY, SLOPE_GROUP_3, PLANT, RUG]);
	let plan = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	apply(&mut world, &plan);
	assert_eq!(
		names_at(&world, (11, 10, 1)),
		[SLOPE_GROUP_3, RUG, FLAT_FLOOR_GROUP_3],
		"the roof tile and the rug stay in order, the floor is last"
	);
}

#[test]
fn a_sloped_roof_floor_that_is_not_solid_does_not_stop_the_scan_but_a_flat_one_over_a_room_does() {
	let mut world = world_with_roofs_over_both_rooms();
	world = put(world, (11, 10, 2), &[FLAT_ROOF_GROUP_3]);
	world = put(world, (11, 10, 1), &[SLOPE_GROUP_3]);
	let plan = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	apply(&mut world, &plan);
	assert_eq!(
		names_at(&world, (11, 10, 1)),
		[SLOPE_GROUP_3, FLAT_FLOOR_GROUP_3],
		"the flat roof piece at level 2 is a floor already: the scan goes on below it to level 1"
	);
	assert_eq!(names_at(&world, (11, 10, 2)), [FLAT_ROOF_GROUP_3]);
}

#[test]
fn the_roof_tile_scan_reaches_three_squares_and_no_further() {
	let mut world = FlatWorld::new(catalog())
		.with_rooms(&[("room_a", 0, vec![[10, 10, 3, 2]]), ("room_b", 0, vec![[13, 10, 2, 2]])]);
	for y in 10..12 {
		for x in 10..13 {
			world = put(world, (x, y, 0), &[FLOOR]);
			world = put(world, (x, y, 1), &[SOMETHING]);
		}
	}
	world = put(world, (15, 10, 1), &[SLOPE_GROUP_3]);
	let plan = plan_roof_floors(&world, over(10, 10, 1)).expect("the first room");
	assert_eq!(
		plan.floors, 2,
		"the squares (12, 10) and (12, 11) reach (15, 10) at three squares, the others do not"
	);
}
