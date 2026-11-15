//! The look-in of the cut-away reads the sides of the player's square that sight crosses from `pz-vision`'s step rules (spec `spec/render/cutaway.md`
//! C8): a window and a doorway pass, a glass door passes shut, a wall and a shut wooden door stop it.

use std::path::Path;

use pz_render_shared::scene::Facing;
use pz_render_shared::world::cutaway::peek::{Side, peeked_room};
use pz_render_shared::world::cutaway::{Player, SquareMap};
use pz_render_shared::world::{Area, ModelledSight, RenderTables, RenderWorld, build_square_map};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{ObjectKind, RoomId, TileCatalog};

const SIZE: i32 = 21;
const PLAYER_SQUARE: (i32, i32) = (10, 10);
const ROOM_SQUARE: (i32, i32) = (9, 10);
const THE_ROOM: i64 = 5;

fn catalog() -> TileCatalog {
	flat_catalog(&[
		("grass_0", &[], &[]),
		("wall_w", &["collideW", "cutW"], &["WallW"]),
		("window_piece_w", &["collideW", "transparentW", "cutW"], &["WindowW"]),
		("window_w", &["windowW", "transparentW"], &["WindowW"]),
		("door_piece_w", &["cutW"], &["DoorWallW"]),
		("door_w", &["doorW"], &[]),
		("glass_door_w", &["doorW"], &["doorTrans"]),
	])
}

/// A field with a room at the square west of the player and `edge` objects on the player's square (where the west edge between the two lives).
fn field_with(edge: &[(&str, ObjectKind)]) -> FlatWorld {
	let mut world = FlatWorld::new(catalog());
	for y in 0..SIZE {
		for x in 0..SIZE {
			let mut objects = vec![FlatObject::plain("grass_0")];
			if (x, y) == PLAYER_SQUARE {
				objects
					.extend(edge.iter().map(|(sprite, kind)| FlatObject::of_kind(sprite, *kind)));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world.with_room((ROOM_SQUARE.0, ROOM_SQUARE.1, 0), RoomId(THE_ROOM))
}

fn map_of(world: &FlatWorld) -> (SquareMap, Player) {
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(world, &tables);
	let player = Player {
		x: f64::from(PLAYER_SQUARE.0) + 0.5,
		y: f64::from(PLAYER_SQUARE.1) + 0.5,
		level: 0,
		facing: Facing::West,
		flagged: None,
	};
	let area = Area {
		low: (0, 0),
		high: (SIZE, SIZE),
	};
	(build_square_map(&render_world, area, &player, &ModelledSight), player)
}

fn looks_into_the_room(edge: &[(&str, ObjectKind)]) -> bool {
	let (map, player) = map_of(&field_with(edge));
	peeked_room(&map, &player).is_some_and(|peeked| peeked.room == THE_ROOM)
}

#[test]
fn an_open_edge_lets_the_look_in() {
	assert!(looks_into_the_room(&[]));
}

#[test]
fn a_wall_stops_it() {
	assert!(!looks_into_the_room(&[("wall_w", ObjectKind::Plain)]));
}

#[test]
fn a_window_in_the_wall_lets_it_through() {
	assert!(looks_into_the_room(&[
		("window_piece_w", ObjectKind::Plain),
		("window_w", ObjectKind::Window)
	]));
}

#[test]
fn a_doorway_with_no_door_lets_it_through() {
	assert!(looks_into_the_room(&[("door_piece_w", ObjectKind::Plain)]));
}

#[test]
fn a_shut_wooden_door_stops_it_and_a_shut_glass_door_does_not() {
	let wooden = [("door_piece_w", ObjectKind::Plain), ("door_w", ObjectKind::Door)];
	let glass = [("door_piece_w", ObjectKind::Plain), ("glass_door_w", ObjectKind::Door)];
	assert!(!looks_into_the_room(&wooden));
	assert!(looks_into_the_room(&glass));
}

#[test]
fn only_the_side_with_the_open_edge_is_open() {
	let (map, _) = map_of(&field_with(&[("wall_w", ObjectKind::Plain)]));
	assert!(!map.open_sides().contains(Side::West));
	assert!(map.open_sides().contains(Side::North) && map.open_sides().contains(Side::East));
}
