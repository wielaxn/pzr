//! C31 b: a room that is open to the air on a roof level gets no floor there: one of the edges round its rectangles holds a hoppable
//! element or a window.

use pz_data_maps::{Room, SquareRect};

use super::ground::Ground;
use crate::view::SquarePos;

/// The tile flags that open an edge: the hoppable and the window flags of the axis (the north-south edges use the N names, the others
/// the W names).
const NORTH_SOUTH_OPENINGS: [&str; 3] = ["HoppableN", "windowN", "WindowN"];
const WEST_EAST_OPENINGS: [&str; 3] = ["HoppableW", "windowW", "WindowW"];

#[derive(Clone, Copy)]
enum Side {
	North,
	South,
	West,
	East,
}

impl Side {
	/// The square beside the edge, on the far side from `at`.
	fn neighbour(
		self,
		at: SquarePos,
	) -> SquarePos {
		match self {
			Side::North => SquarePos::new(at.x, at.y - 1, at.z),
			Side::South => SquarePos::new(at.x, at.y + 1, at.z),
			Side::West => SquarePos::new(at.x - 1, at.y, at.z),
			Side::East => SquarePos::new(at.x + 1, at.y, at.z),
		}
	}

	/// The square that holds the pieces of the edge: the north and west edges of a square belong to it, its south and east edges to the
	/// square beside it.
	fn edge_holder(
		self,
		at: SquarePos,
	) -> SquarePos {
		match self {
			Side::North | Side::West => at,
			Side::South | Side::East => self.neighbour(at),
		}
	}

	fn openings(self) -> &'static [&'static str; 3] {
		match self {
			Side::North | Side::South => &NORTH_SOUTH_OPENINGS,
			Side::West | Side::East => &WEST_EAST_OPENINGS,
		}
	}
}

/// The edge of the square on this side holds a hoppable element or a window, and both squares beside the edge exist.
fn edge_is_open(
	ground: &Ground<'_>,
	at: SquarePos,
	side: Side,
) -> bool {
	if !ground.exists(at) || !ground.exists(side.neighbour(at)) {
		return false;
	}
	ground.sprites(side.edge_holder(at)).into_iter().any(|sprite| {
		ground
			.definition(sprite)
			.is_some_and(|tile| side.openings().iter().any(|flag| tile.has_flag(flag)))
	})
}

fn rectangle_is_open(
	ground: &Ground<'_>,
	rect: &SquareRect,
	level: i32,
) -> bool {
	let (last_x, last_y) = (rect.x + rect.width - 1, rect.y + rect.height - 1);
	let at = |x, y| SquarePos::new(x, y, level);
	let along_x = (rect.x..=last_x).any(|x| {
		edge_is_open(ground, at(x, rect.y), Side::North)
			|| edge_is_open(ground, at(x, last_y), Side::South)
	});
	let along_y = (rect.y..=last_y).any(|y| {
		edge_is_open(ground, at(rect.x, y), Side::West)
			|| edge_is_open(ground, at(last_x, y), Side::East)
	});
	along_x || along_y
}

/// The room is open on `level`: a level above the room's own where one of the rectangles' edges is hoppable or holds a window.
pub(super) fn room_is_open_on(
	ground: &Ground<'_>,
	room: &Room,
	level: i32,
) -> bool {
	level > room.level && room.rects.iter().any(|rect| rectangle_is_open(ground, rect, level))
}
