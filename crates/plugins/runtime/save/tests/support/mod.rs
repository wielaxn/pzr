//! Shared by the stage test and the benchmark: a hand-built world with a door in the square (2, 2) of every chunk of a block, and the
//! chunk file a save of that world starts from.

use pz_save::chunk::{
	AttachmentState, Blending, ChunkFile, LevelSquare, NaturalGround, Square, SquareColumn,
	SquareExtras,
};
use pz_save::object::{CommonObject, Door, ObjectBody, ObjectKind, SquareObject, TileObject};
use pz_world::build::column_place;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{ObjectKind as WorldKind, SquarePos};

/// The place of the door in its chunk.
pub const DOOR_PLACE: (i32, i32) = (2, 2);
/// The sprite ids `flat_catalog` gives the two tiles, in the order of the list.
pub const FLOOR_SPRITE: i32 = 1;
pub const DOOR_SPRITE: i32 = 2;
/// A number a saved door carries that the world knows nothing about: it must come back unchanged.
pub const DOOR_HEALTH: i32 = 777;
/// The place of the door in its square's list.
pub const DOOR_INDEX: usize = 1;
const LEVEL: i32 = 0;
const CHUNK_SIDE: i32 = 8;

/// The square of the door in the chunk at `chunk`.
pub fn door_square(chunk: (i32, i32)) -> SquarePos {
	SquarePos::from((
		chunk.0 * CHUNK_SIDE + DOOR_PLACE.0,
		chunk.1 * CHUNK_SIDE + DOOR_PLACE.1,
		LEVEL,
	))
}

/// A world with the door square of every chunk of a `side` by `side` block starting at the chunk (0, 0).
pub fn flat_world(side: i32) -> FlatWorld {
	let tiles = flat_catalog(&[
		("floor", &["solidfloor"], &[]),
		("door_shut", &["collideN", "doorN"], &[]),
	]);
	let objects = [FlatObject::plain("floor"), FlatObject::of_kind("door_shut", WorldKind::Door)];
	let mut world = FlatWorld::new(tiles);
	for x in 0..side {
		for y in 0..side {
			world = world.with_square(door_square((x, y)), &objects);
		}
	}
	world
}

pub fn tile(
	sprite: i32,
	kind: ObjectKind,
) -> SquareObject {
	SquareObject {
		in_special_list: false,
		in_world_item_list: false,
		body: ObjectBody::Tile(Box::new(TileObject {
			common: CommonObject::plain(sprite),
			kind,
		})),
	}
}

pub fn shut_door() -> Door {
	Door {
		open: false,
		locked: false,
		north: true,
		health: DOOR_HEALTH,
		max_health: DOOR_HEALTH,
		closed_sprite: DOOR_SPRITE,
		open_sprite: DOOR_SPRITE + 1,
		key_id: 0,
		locked_by_key: false,
		has_curtain: false,
		curtain_open: false,
		curtain_inside: false,
	}
}

/// A chunk file with one square holding `objects`, at the place of the door.
pub fn chunk_file(objects: Vec<SquareObject>) -> ChunkFile {
	let mut columns = vec![SquareColumn::default(); 64];
	let place = door_square((0, 0)).local();
	let index = (0..64).find(|&index| column_place(index) == place).expect("a column");
	columns[index].squares.push(LevelSquare {
		level: LEVEL,
		square: Square {
			natural_ground: NaturalGround::Uninitialised,
			objects,
			overlay_done: true,
			has_roof: true,
			extras: SquareExtras::default(),
			seen: 0,
		},
	});
	ChunkFile {
		blending: Blending {
			done_full: false,
			modified_sides: 0,
			done_partial: false,
			depth: None,
		},
		attachments: AttachmentState {
			done_full: true,
			state: 31,
			partial_squares: Vec::new(),
		},
		highest_level: LEVEL,
		lowest_level: LEVEL,
		floor_blood: Vec::new(),
		columns,
		erosion: None,
		generators: Vec::new(),
		loot_respawn_hour: -1,
		spawned_rooms: vec![42],
	}
}

/// The file that agrees with the world of [`flat_world`]: the floor and a shut door.
pub fn matching_file() -> ChunkFile {
	chunk_file(vec![
		tile(FLOOR_SPRITE, ObjectKind::Plain),
		tile(DOOR_SPRITE, ObjectKind::Door(shut_door())),
	])
}
