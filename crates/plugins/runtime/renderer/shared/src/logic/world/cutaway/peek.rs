//! Looking in from outside: a player at a window or a doorway, facing it, sees the room behind it opened up (cutaway.md C8).

use super::Player;
use super::flags::CutFlags;
use super::runs::Direction;
use super::squares::{BuildingRect, Place, RoomKey, SquareMap};
use crate::scene::Facing;

/// One of the four squares beside the player's, in the order the look-in tries them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
	North,
	West,
	South,
	East,
}

impl Side {
	/// C8: the order the neighbours are tried in.
	pub const IN_ORDER: [Side; 4] = [Side::North, Side::West, Side::South, Side::East];

	/// The square of this side next to a place.
	pub fn of(
		self,
		(x, y, z): Place,
	) -> Place {
		match self {
			Side::North => (x, y - 1, z),
			Side::West => (x - 1, y, z),
			Side::South => (x, y + 1, z),
			Side::East => (x + 1, y, z),
		}
	}

	/// C8: a neighbour is tried for the three facings that point at it: north for NW, N and NE, west for SW, W and NW, south for SE, S
	/// and SW, east for NE, E and SE.
	fn is_faced_by(
		self,
		facing: Facing,
	) -> bool {
		match self {
			Side::North => matches!(facing, Facing::NorthWest | Facing::North | Facing::NorthEast),
			Side::West => matches!(facing, Facing::SouthWest | Facing::West | Facing::NorthWest),
			Side::South => matches!(facing, Facing::SouthEast | Facing::South | Facing::SouthWest),
			Side::East => matches!(facing, Facing::NorthEast | Facing::East | Facing::SouthEast),
		}
	}

	fn bit(self) -> u8 {
		1 << self as u8
	}
}

/// The sides of the player's square that sight passes across (the edge test of C8, worked out by `pz-vision`'s step rules with doors
/// honoured, from the neighbour into the player's square).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpenSides(u8);

impl OpenSides {
	pub fn with(
		mut self,
		side: Side,
	) -> OpenSides {
		self.0 |= side.bit();
		self
	}

	pub fn contains(
		self,
		side: Side,
	) -> bool {
		self.0 & side.bit() != 0
	}
}

/// C8: the room that shows through a window or doorway beside the player, and the building it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeekedRoom {
	pub room: RoomKey,
	pub building: Option<BuildingRect>,
}

/// C8: the first neighbour (north, west, south, east) in the direction the player faces that has a room and that sight passes into from the
/// player's square. Only for a player whose own square has no room.
pub fn peeked_room(
	map: &SquareMap,
	player: &Player,
) -> Option<PeekedRoom> {
	let own = player.square();
	if map.cutaway_room_of(own.0, own.1, own.2).is_some() {
		return None;
	}
	Side::IN_ORDER
		.into_iter()
		.filter(|side| side.is_faced_by(player.facing) && map.open_sides().contains(*side))
		.find_map(|side| {
			let (x, y, z) = side.of(own);
			let room = map.room_of(x, y, z)?;
			Some(PeekedRoom {
				room,
				building: map.building_of(x, y, z),
			})
		})
}

/// C8 (d): the squares of the two rows and two columns the player's position touches cut their walls, whatever is behind them: a north wall on
/// his row or the row south of it, at his column or the column east of it, and a west wall the same way. The square must hold an object.
pub fn strip_flags(
	map: &SquareMap,
	player: &Player,
) -> CutFlags {
	let mut flags = CutFlags::default();
	let (column, row) = (player.x.floor() as i32, player.y.floor() as i32);
	for y in row..=row + 1 {
		for x in column..=column + 1 {
			let Some(square) = map.get(x, y, player.level) else {
				continue;
			};
			if !square.has_objects() {
				continue;
			}
			if square.walls.north_wall_like {
				flags.add((x, y, player.level), Direction::North.flag());
			}
			if square.walls.west_wall_like {
				flags.add((x, y, player.level), Direction::West.flag());
			}
		}
	}
	flags
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::world::cutaway::{SquareFacts, WallPieces};

	const WEST_ROOM: RoomKey = 7;
	const NORTH_ROOM: RoomKey = 8;
	const THE_BUILDING: BuildingRect = (10, 10, 4, 4);

	fn square(
		room: Option<RoomKey>,
		walls: WallPieces,
	) -> SquareFacts {
		SquareFacts {
			object_count: 1,
			room,
			building: room.map(|_| THE_BUILDING),
			walls,
			..SquareFacts::default()
		}
	}

	/// The player stands on (20, 20) outside; a room lies west of him (19, 20) and another north (20, 19); every edge is open to sight
	/// until a test closes one.
	fn crossing(open: OpenSides) -> SquareMap {
		let mut map = SquareMap::new();
		for x in 18..23 {
			for y in 18..23 {
				let room = match (x, y) {
					(19, 20) => Some(WEST_ROOM),
					(20, 19) => Some(NORTH_ROOM),
					_ => None,
				};
				map.insert_with_sight((x, y, 0), square(room, WallPieces::default()), (true, true));
			}
		}
		map.set_open_sides(open);
		map
	}

	fn all_open() -> OpenSides {
		Side::IN_ORDER.into_iter().fold(OpenSides::default(), OpenSides::with)
	}

	fn standing_on_20_20(facing: Facing) -> Player {
		Player {
			x: 20.5,
			y: 20.5,
			level: 0,
			facing,
			flagged: None,
		}
	}

	fn peeked(
		map: &SquareMap,
		facing: Facing,
	) -> Option<RoomKey> {
		peeked_room(map, &standing_on_20_20(facing)).map(|peeked| peeked.room)
	}

	#[test]
	fn each_facing_looks_at_the_neighbours_in_front_of_it() {
		let map = crossing(all_open());
		assert_eq!(peeked(&map, Facing::West), Some(WEST_ROOM));
		assert_eq!(
			peeked(&map, Facing::SouthWest),
			Some(WEST_ROOM),
			"south-west tries west and south"
		);
		assert_eq!(peeked(&map, Facing::North), Some(NORTH_ROOM));
		assert_eq!(
			peeked(&map, Facing::NorthEast),
			Some(NORTH_ROOM),
			"north-east tries north and east"
		);
		assert_eq!(peeked(&map, Facing::East), None, "nothing east");
		assert_eq!(peeked(&map, Facing::South), None, "nothing south");
		assert_eq!(peeked(&map, Facing::SouthEast), None);
	}

	#[test]
	fn north_is_tried_before_west() {
		let map = crossing(all_open());
		assert_eq!(peeked(&map, Facing::NorthWest), Some(NORTH_ROOM));
	}

	#[test]
	fn a_blocked_edge_hands_the_look_on_to_the_next_neighbour() {
		let only_west = OpenSides::default().with(Side::West);
		let map = crossing(only_west);
		assert_eq!(peeked(&map, Facing::NorthWest), Some(WEST_ROOM));
		assert_eq!(peeked(&map, Facing::North), None, "the north edge is shut");
		assert_eq!(peeked(&crossing(OpenSides::default()), Facing::West), None);
	}

	#[test]
	fn a_player_in_a_room_peeks_at_nothing() {
		let mut map = crossing(all_open());
		map.insert_with_sight(
			(20, 20, 0),
			square(Some(WEST_ROOM), WallPieces::default()),
			(true, true),
		);
		assert_eq!(peeked(&map, Facing::West), None);
	}

	#[test]
	fn the_peeked_room_names_its_building() {
		let map = crossing(all_open());
		let peeked = peeked_room(&map, &standing_on_20_20(Facing::West)).expect("a peek");
		assert_eq!(peeked.building, Some(THE_BUILDING));
	}

	#[test]
	fn the_strip_cuts_the_walls_of_the_four_squares_the_position_touches_and_no_others() {
		let mut map = SquareMap::new();
		let walls = WallPieces {
			north_wall_like: true,
			west_wall_like: true,
			..WallPieces::default()
		};
		for x in 18..24 {
			for y in 18..24 {
				map.insert_with_sight((x, y, 0), square(None, walls), (false, false));
			}
		}
		let flags = strip_flags(&map, &standing_on_20_20(Facing::West));
		for place in [(20, 20, 0), (21, 20, 0), (20, 21, 0), (21, 21, 0)] {
			assert_eq!(flags.of(place.0, place.1, place.2), 3, "{place:?}");
		}
		assert_eq!(flags.len(), 4, "the squares behind and beside the strip stay whole");
	}

	#[test]
	fn the_strip_skips_a_square_with_no_object() {
		let mut map = SquareMap::new();
		let walls = WallPieces {
			north_wall_like: true,
			..WallPieces::default()
		};
		let mut empty = square(None, walls);
		empty.object_count = 0;
		map.insert_with_sight((20, 20, 0), empty, (false, false));
		map.insert_with_sight((21, 20, 0), square(None, walls), (false, false));
		let flags = strip_flags(&map, &standing_on_20_20(Facing::West));
		assert_eq!((flags.of(20, 20, 0), flags.of(21, 20, 0)), (0, 1));
	}
}
