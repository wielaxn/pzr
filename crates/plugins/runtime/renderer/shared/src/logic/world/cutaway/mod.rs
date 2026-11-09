//! Cut-away walls (spec `spec/render/cutaway.md` C1 to C7): which squares have their north or west wall cut for the player.
//!
//! - [`squares`] is what the rules need to know of each square; [`runs`] finds the wall runs.
//! - [`interior`] cuts the walls in front of the rooms the player is in, [`fences`] the fences and free walls, [`collapsed`] all
//!   walls of the buildings in front of a player who is outside.
//!
//! The selection is worked out from scratch for each picture; the game works it out when something changes and keeps it (C4),
//! which gives the same result once the scene has settled.

mod chunk_facts;
pub mod collapsed;
pub mod fences;
mod flags;
pub mod interior;
pub mod mask_choice;
pub mod runs;
pub mod squares;

pub use chunk_facts::{ChunkFacts, MAP_LEVELS};
pub use flags::CutFlags;
pub use squares::{
	BuildingRect, ListedSight, LockedSight, Place, RoomKey, SightAnswers, SquareFacts, SquareMap,
	WallPieces,
};

use crate::scene::Facing;

/// C6: which half of its square the player is in decides which list of buildings is tried first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Half {
	Left,
	Right,
}

impl Half {
	pub fn other(self) -> Half {
		match self {
			Half::Left => Half::Right,
			Half::Right => Half::Left,
		}
	}
}

/// The player: his exact place, level and facing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Player {
	pub x: f64,
	pub y: f64,
	pub level: i32,
	pub facing: Facing,
}

impl Player {
	/// The square he stands on.
	pub fn square(&self) -> Place {
		(self.x.floor() as i32, self.y.floor() as i32, self.level)
	}

	/// C1: the point lies in front of the player: the vector to it has a positive dot product with the facing.
	pub fn has_in_front(
		&self,
		x: f64,
		y: f64,
	) -> bool {
		let (fx, fy) = self.facing.direction();
		fx * (x - self.x) + fy * (y - self.y) > 0.0
	}
}

/// What the rules decided: the cut flags and the buildings that are collapsed (the player's own when he is in a room).
#[derive(Debug, Clone, Default)]
pub struct CutSelection {
	pub flags: CutFlags,
	pub collapsed: Vec<BuildingRect>,
}

/// C1 to C7: the cut flags for the player on a map of squares.
pub fn cut_flags(
	map: &SquareMap,
	player: &Player,
) -> CutFlags {
	select_cuts(map, player).flags
}

/// C1 to C7 with the collapsed buildings, the roof parapet cut with its building as in the stock picture (Q240).
pub fn select_cuts(
	map: &SquareMap,
	player: &Player,
) -> CutSelection {
	select_cuts_under(map, player, true)
}

/// C1 to C7 with the collapsed buildings; `parapet_is_cut` says whether the walls on the level above a collapsed building are cut with it
/// (Q240).
pub fn select_cuts_under(
	map: &SquareMap,
	player: &Player,
	parapet_is_cut: bool,
) -> CutSelection {
	let rooms = interior::players_rooms(map, player);
	let mut flags = interior::interior_flags(map, player, &rooms);
	flags.merge(fences::fence_flags(map, player));
	let own = player.square();
	let collapsed = if rooms.is_empty() {
		let collapsed = collapsed::collapsed_buildings(map, player);
		flags.merge(collapsed::collapsed_wall_flags(map, player, &collapsed));
		if parapet_is_cut {
			// pzr:quirk Q240 faithful.render.cutout.roof-parapet the south and east parapet of a roof over a collapsed building is cut with the building
			flags.merge(collapsed::roof_parapet_flags(map, player, &collapsed));
		}
		collapsed.into_iter().collect()
	} else {
		// A player in a room still sees the roofs of the buildings in front of him gone (C15, measured on the interior scenes); the
		// walls of those buildings are cut only for a player outside every room (C7), which the flag checks confirm.
		let own_building = map.building_of(own.0, own.1, own.2);
		let others = collapsed::collapsed_buildings(map, player)
			.into_iter()
			.filter(|b| Some(*b) != own_building);
		own_building.into_iter().chain(others).collect()
	};
	CutSelection {
		flags,
		collapsed,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn square(
		room: Option<RoomKey>,
		north_wall: bool,
	) -> SquareFacts {
		SquareFacts {
			object_count: 1,
			room,
			building: room.map(|_| (0, 0, 20, 20)),
			walls: WallPieces {
				north_wall_like: north_wall,
				..WallPieces::default()
			},
		}
	}

	/// A room of 4 by 4 squares at (10, 10); the wall on its south side is the north wall of the row y = 14 (outside the room).
	fn room_with_a_south_wall() -> SquareMap {
		let mut map = SquareMap::new();
		for x in 8..16 {
			for y in 6..16 {
				let in_room = (10..14).contains(&x) && (10..14).contains(&y);
				map.insert_with_sight(
					(x, y, 0),
					square(in_room.then_some(7), y == 14),
					(true, true),
				);
			}
		}
		map
	}

	fn player_at(
		x: f64,
		y: f64,
	) -> Player {
		Player {
			x,
			y,
			level: 0,
			facing: Facing::South,
		}
	}

	#[test]
	fn a_player_in_a_room_has_the_wall_in_front_of_the_room_cut() {
		let map = room_with_a_south_wall();
		let flags = cut_flags(&map, &player_at(11.5, 11.5));
		assert_eq!(flags.of(11, 14, 0), 1, "the wall south of the room is cut");
		assert_eq!(flags.of(11, 9, 0), 0, "nothing else is");
	}

	#[test]
	fn a_wall_behind_the_room_stays_whole() {
		let mut map = room_with_a_south_wall();
		for x in 10..14 {
			map.insert_with_sight((x, 6, 0), square(None, true), (true, true));
		}
		let flags = cut_flags(&map, &player_at(11.5, 11.5));
		assert_eq!(flags.of(11, 6, 0), 0);
		assert_eq!(flags.of(11, 14, 0), 1);
	}
}
