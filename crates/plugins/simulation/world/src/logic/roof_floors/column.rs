//! C31 b: the square in the column above one square of a room that gets the floor, and the roof tile that decides its picture.

use pz_data_maps::Room;

use super::ground::Ground;
use super::open_edges::room_is_open_on;
use super::roof_tiles::is_roof_piece_with_height;
use crate::view::{SpriteId, SquarePos};

/// The scan of a column starts at this level.
const TOP_LEVEL: i32 = 7;
/// A candidate qualifies by a roof tile within this many squares in x and in y.
const ROOF_REACH: i32 = 3;

/// A square of the column that gets the floor and the roof tile that made it qualify.
pub(super) struct FloorPlace {
	pub at: SquarePos,
	pub roof_tile: SpriteId,
}

/// The squares of the column over (`x`, `y`) above `room_level` that could take the floor, highest first.
fn candidates(
	ground: &Ground<'_>,
	(x, y): (i32, i32),
	room_level: i32,
) -> Vec<SquarePos> {
	let mut found = Vec::new();
	let mut absent_above = false;
	let mut z = TOP_LEVEL;
	while z > room_level {
		let at = SquarePos::new(x, y, z);
		if !ground.has_square(at) && !ground.exists(at) {
			if z == room_level + 1 && z > 0 && !ground.stairs_below(at) {
				found.push(at);
			}
			absent_above = true;
			z -= 1;
			continue;
		}
		if ground.has_square(at) && ground.is_solid_floor(at) {
			match solid_square_verdict(ground, at, absent_above) {
				SolidSquare::GoOnDown => {
					absent_above = false;
					z -= 1;
					continue;
				}
				SolidSquare::EndsScan {
					square_above_is_candidate,
				} => {
					if square_above_is_candidate {
						found.push(SquarePos::new(x, y, z + 1));
					}
					break;
				}
			}
		}
		if ground.stairs_below(at) {
			break;
		}
		absent_above = false;
		found.push(at);
		z -= 1;
	}
	found
}

enum SolidSquare {
	/// A flat roof tile over a square with no room: the scan goes on below it.
	GoOnDown,
	EndsScan {
		/// A room's floor ends the scan and the missing square above it is a candidate.
		square_above_is_candidate: bool,
	},
}

/// What a square that is a solid floor does to the scan.
fn solid_square_verdict(
	ground: &Ground<'_>,
	at: SquarePos,
	absent_above: bool,
) -> SolidSquare {
	if ground.room(at).is_some() {
		return SolidSquare::EndsScan {
			square_above_is_candidate: absent_above,
		};
	}
	let below = SquarePos::new(at.x, at.y, at.z - 1);
	let flat_roof_floor =
		ground.floor_sprite(at).and_then(|sprite| ground.definition(sprite)).is_some_and(|tile| {
			super::roof_tiles::is_roof_piece(tile) && !is_roof_piece_with_height(tile)
		});
	if flat_roof_floor && ground.has_square(below) && ground.room(below).is_none() {
		SolidSquare::GoOnDown
	} else {
		SolidSquare::EndsScan {
			square_above_is_candidate: false,
		}
	}
}

/// The roof tile that qualifies a candidate: its own, else the tile above, else the first within reach.
fn qualifying_tile(
	ground: &Ground<'_>,
	candidate: SquarePos,
) -> Option<SpriteId> {
	ground.roof_tile_at(candidate).or_else(|| ground.roof_tile_near(candidate, ROOF_REACH))
}

/// C31 b: where the column over (`x`, `y`) of `room` gets its floor: the highest candidate that qualifies, none when a candidate with no
/// room of its own is on a level where the room is open.
pub(super) fn floor_place(
	ground: &Ground<'_>,
	room: &Room,
	xy: (i32, i32),
) -> Option<FloorPlace> {
	for candidate in candidates(ground, xy, room.level) {
		if ground.room(candidate).is_none() && room_is_open_on(ground, room, candidate.z) {
			return None;
		}
		if let Some(roof_tile) = qualifying_tile(ground, candidate) {
			return Some(FloorPlace {
				at: candidate,
				roof_tile,
			});
		}
	}
	None
}
