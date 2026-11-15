//! Cut-away walls (spec `spec/render/cutaway.md` C1 to C8): which squares have their north or west wall cut for the player.
//!
//! - [`squares`] is what the rules need to know of each square; [`runs`] finds the wall runs.
//! - [`interior`] cuts the walls in front of the rooms the player is in, [`fences`] the fences and free walls, [`collapsed`] all
//!   walls of the buildings in front of a player who is outside, [`peek`] the room a player outside looks into through a window or doorway.
//!
//! The selection is worked out from scratch for each picture; the game works it out when something changes and keeps it (C4),
//! which gives the same result once the scene has settled.

mod chunk_facts;
pub mod collapsed;
pub mod fences;
mod flags;
pub mod interior;
pub mod mask_choice;
pub mod peek;
pub mod runs;
pub mod squares;

pub use chunk_facts::{ChunkFacts, HIGHEST_LEVEL, LOWEST_LEVEL, MAP_LEVELS};
pub use flags::CutFlags;
pub use squares::{
	BuildingRect, LEVELS_SEEN_ACROSS, ListedSight, LockedSight, Place, RoofRoom, RoomKey,
	SightAnswers, SquareFacts, SquareMap, WallPieces,
};

use crate::scene::Facing;
use crate::types::flagged_view::FlaggedView;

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
	/// The view the played character's could-see and can-see flags come from (`ViewDescription::flagged`); `None`: his place and facing.
	pub flagged: Option<FlaggedView>,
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

/// C1 to C8 with the collapsed buildings.
pub fn select_cuts(
	map: &SquareMap,
	player: &Player,
) -> CutSelection {
	let rooms = interior::players_rooms(map, player);
	if rooms.is_empty()
		&& let Some(peeked) = peek::peeked_room(map, player)
	{
		return selection_looking_in(map, player, peeked);
	}
	let mut flags = interior::interior_flags(map, player, &rooms);
	flags.merge(fences::fence_flags(map, player));
	let own = player.square();
	let collapsed = if rooms.is_empty() {
		let collapsed = collapsed::collapsed_buildings(map, player);
		flags.merge(collapsed::collapsed_wall_flags(map, player, &collapsed));
		collapsed.into_iter().collect()
	} else {
		// A player in a room still sees the roofs of the buildings in front of him gone (C15, measured on the interior scenes); the
		// walls of those buildings are cut only for a player outside every room (C7), which the flag checks confirm.
		let own_building = map.cutaway_building_of(own.0, own.1, own.2);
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

/// C8: a player outside who looks into the room beside him: that room alone is his, its building collapses with the buildings in front of
/// him, the walls of those other buildings stay whole (C7 is not used), and the strip beside him is cut.
fn selection_looking_in(
	map: &SquareMap,
	player: &Player,
	peeked: peek::PeekedRoom,
) -> CutSelection {
	let mut flags = interior::interior_flags(map, player, &[peeked.room]);
	flags.merge(peek::strip_flags(map, player));
	flags.merge(fences::fence_flags(map, player));
	let mut collapsed = collapsed::collapsed_buildings(map, player);
	collapsed.extend(peeked.building);
	CutSelection {
		flags,
		collapsed: collapsed.into_iter().collect(),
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
			..SquareFacts::default()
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
			flagged: None,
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

	const HOUSE: BuildingRect = (14, 18, 6, 4);
	const NEIGHBOUR_HOUSE: BuildingRect = (22, 21, 3, 3);

	/// A player outside at (20, 20): the room of a house lies west of him (19, 20), another house lies south-east (22 to 24, 21 to 23), and a
	/// row of north walls runs along y = 21 from x = 20 to 24 (one chunk, x 16 to 23, and one more square).
	fn outside_a_house_with_another_in_front(open_to_the_west: bool) -> SquareMap {
		let mut map = SquareMap::new();
		for x in 14..28 {
			for y in 14..28 {
				let (room, building) = match (x, y) {
					(19, 20) => (Some(7), Some(HOUSE)),
					(22..=24, 21..=23) => (Some(8), Some(NEIGHBOUR_HOUSE)),
					_ => (None, None),
				};
				let facts = SquareFacts {
					object_count: 1,
					room,
					building,
					walls: WallPieces {
						north_wall_like: y == 21 && x >= 20,
						..WallPieces::default()
					},
					..SquareFacts::default()
				};
				map.insert_with_sight((x, y, 0), facts, (true, true));
			}
		}
		if open_to_the_west {
			map.set_open_sides(peek::OpenSides::default().with(peek::Side::West));
		}
		map
	}

	fn facing_west_at_the_house() -> Player {
		Player {
			x: 20.5,
			y: 20.5,
			level: 0,
			facing: Facing::West,
			flagged: None,
		}
	}

	#[test]
	fn a_player_looking_in_has_the_peeked_room_alone_and_the_walls_of_the_other_house_stay_whole() {
		let map = outside_a_house_with_another_in_front(true);
		let selection = select_cuts(&map, &facing_west_at_the_house());
		assert_eq!(selection.flags.of(20, 21, 0), 1, "the wall in front of the peeked room");
		assert_eq!(selection.flags.of(21, 21, 0), 1, "the strip beside the player");
		assert_eq!(selection.flags.of(22, 21, 0), 0, "the other house's wall is not cut by C7");
		assert_eq!(selection.flags.of(23, 21, 0), 0);
		assert!(selection.collapsed.contains(&HOUSE), "the peeked building loses its roof");
		assert!(
			selection.collapsed.contains(&NEIGHBOUR_HOUSE),
			"the house in front still collapses"
		);
	}

	#[test]
	fn a_player_outside_with_no_open_edge_cuts_every_wall_of_the_house_in_front() {
		let map = outside_a_house_with_another_in_front(false);
		let selection = select_cuts(&map, &facing_west_at_the_house());
		assert_eq!(selection.flags.of(22, 21, 0), 1);
		assert_eq!(selection.flags.of(23, 21, 0), 1);
	}

	const ROOF_LEVEL: i32 = 1;
	const BUILDING_UNDER_THE_ROOF: BuildingRect = (10, 10, 4, 4);

	/// The level above a building at (10, 10, 4 by 4): squares with a solid floor, those inside the building and in the ring of one square
	/// round it roof rooms of it, a parapet (north wall pieces) along the row y = 14 south of the building, and nothing else cut.
	fn a_roof_over_a_building() -> SquareMap {
		let mut map = SquareMap::new();
		for x in 6..18 {
			for y in 6..18 {
				let in_ring = (9..15).contains(&x) && (9..15).contains(&y);
				let roof_room =
					in_ring.then(|| RoofRoom::of_building(BUILDING_UNDER_THE_ROOF, ROOF_LEVEL));
				let facts = SquareFacts {
					object_count: 1,
					roof_room,
					walls: WallPieces {
						north_wall_like: y == 14 && (10..14).contains(&x),
						..WallPieces::default()
					},
					..SquareFacts::default()
				};
				map.insert_with_sight((x, y, ROOF_LEVEL), facts, (true, true));
			}
		}
		map
	}

	fn player_on_the_roof_at(
		x: f64,
		y: f64,
	) -> Player {
		Player {
			x,
			y,
			level: ROOF_LEVEL,
			facing: Facing::South,
			flagged: None,
		}
	}

	#[test]
	fn a_player_on_a_roof_is_in_a_room_so_the_parapet_he_could_see_over_is_cut() {
		let map = a_roof_over_a_building();
		let selection = select_cuts(&map, &player_on_the_roof_at(11.5, 12.5));
		assert_eq!(selection.flags.of(11, 14, ROOF_LEVEL), 1, "the parapet south of the player");
		assert_eq!(selection.flags.of(10, 14, ROOF_LEVEL), 1);
		assert_eq!(selection.flags.of(11, 9, ROOF_LEVEL), 0, "nothing else");
	}

	#[test]
	fn the_building_of_the_roof_room_collapses_so_the_levels_above_the_player_are_not_drawn() {
		let map = a_roof_over_a_building();
		let selection = select_cuts(&map, &player_on_the_roof_at(11.5, 12.5));
		assert_eq!(selection.collapsed, [BUILDING_UNDER_THE_ROOF]);
	}

	#[test]
	fn a_player_on_a_roof_looks_into_no_room() {
		let mut map = a_roof_over_a_building();
		map.set_open_sides(peek::OpenSides::default().with(peek::Side::North));
		let mut player = player_on_the_roof_at(11.5, 9.5);
		player.facing = Facing::North;
		assert!(peek::peeked_room(&map, &player).is_none());
	}
}
