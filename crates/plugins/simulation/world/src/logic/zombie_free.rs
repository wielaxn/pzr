//! The zombie-free start: where no zombie may be placed for the first seconds of a new character (spec/sim/live-start.md LS11, spec/sim/player-creation.md
//! PW5). The sandbox option `ZombieLore.PlayerSpawnZombieRemoval` says how wide the place is: the building of the start and the squares round it (1), the
//! building (2), the room (3) or nothing (4). A start outside any building registers nothing.

use crate::view::{BuildingId, RoomId, SquareArea, SquarePos, WorldView};

/// How far round the start building's bounds the zombie-free place reaches with the option at 1 (live-start LS11).
pub const ZOMBIE_FREE_MARGIN_SQUARES: i32 = 15;

const IN_THE_BUILDING: u8 = 2;
const IN_THE_ROOM: u8 = 3;
const UNRESTRICTED: u8 = 4;

/// What the option `ZombieLore.PlayerSpawnZombieRemoval` asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnRemoval {
	/// 1: the start building and the squares within 15 of its bounds.
	AroundBuilding,
	/// 2: the start building.
	InBuilding,
	/// 3: the start room.
	InRoom,
	/// 4: no limit.
	Unrestricted,
}

impl SpawnRemoval {
	/// The value of the sandbox option; a value outside 1 to 4 is read as the default, 1.
	pub fn from_option(value: u8) -> SpawnRemoval {
		match value {
			IN_THE_BUILDING => SpawnRemoval::InBuilding,
			IN_THE_ROOM => SpawnRemoval::InRoom,
			UNRESTRICTED => SpawnRemoval::Unrestricted,
			_ => SpawnRemoval::AroundBuilding,
		}
	}
}

/// A place where no zombie is put: what the start registers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZombieFreePlace {
	/// The squares of a rectangle, on every level.
	Rectangle(SquareArea),
	/// The squares that belong to a building.
	Building(BuildingId),
	/// The squares of a room.
	Room(RoomId),
}

impl ZombieFreePlace {
	/// The place a start on `square` registers under `removal`, or none: the option at 4, or a start outside any building.
	pub fn for_start(
		world: &dyn WorldView,
		square: SquarePos,
		removal: SpawnRemoval,
	) -> Option<ZombieFreePlace> {
		if removal == SpawnRemoval::Unrestricted {
			return None;
		}
		let room = world.room_at(square)?;
		let building = world.building_of_room(RoomId(room.id))?;
		Some(match removal {
			SpawnRemoval::InRoom => ZombieFreePlace::Room(RoomId(room.id)),
			SpawnRemoval::InBuilding => ZombieFreePlace::Building(building),
			_ => ZombieFreePlace::Rectangle(around_bounds(world, building)),
		})
	}

	/// Whether a zombie placed on `square` would stand in this place.
	pub fn holds(
		&self,
		world: &dyn WorldView,
		square: SquarePos,
	) -> bool {
		match self {
			ZombieFreePlace::Rectangle(area) => {
				(area.low.0..area.high.0).contains(&square.x)
					&& (area.low.1..area.high.1).contains(&square.y)
			}
			ZombieFreePlace::Building(building) => world.building_at(square) == Some(*building),
			ZombieFreePlace::Room(room) => {
				world.room_at(square).is_some_and(|found| RoomId(found.id) == *room)
			}
		}
	}
}

/// The bounds of a building with [`ZOMBIE_FREE_MARGIN_SQUARES`] on every side.
fn around_bounds(
	world: &dyn WorldView,
	building: BuildingId,
) -> SquareArea {
	let bounds = world.building(building).bounds;
	SquareArea::new(
		(bounds.x - ZOMBIE_FREE_MARGIN_SQUARES, bounds.y - ZOMBIE_FREE_MARGIN_SQUARES),
		(bounds.x2 + ZOMBIE_FREE_MARGIN_SQUARES, bounds.y2 + ZOMBIE_FREE_MARGIN_SQUARES),
	)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::fake::{FlatWorld, flat_catalog};

	/// A world with a house from (10, 10) to (20, 15) and a shed at (40, 10), each a room of a building of its own.
	fn town() -> FlatWorld {
		FlatWorld::new(flat_catalog(&[])).with_rooms(&[
			("kitchen", 0, vec![[10, 10, 5, 5], [15, 10, 5, 5]]),
			("shed", 0, vec![[40, 10, 3, 3]]),
		])
	}

	fn square(
		x: i32,
		y: i32,
	) -> SquarePos {
		SquarePos::new(x, y, 0)
	}

	#[test]
	fn the_option_values_read_as_the_four_places() {
		assert_eq!(SpawnRemoval::from_option(1), SpawnRemoval::AroundBuilding);
		assert_eq!(SpawnRemoval::from_option(2), SpawnRemoval::InBuilding);
		assert_eq!(SpawnRemoval::from_option(3), SpawnRemoval::InRoom);
		assert_eq!(SpawnRemoval::from_option(4), SpawnRemoval::Unrestricted);
	}

	#[test]
	fn with_the_option_at_1_the_place_is_the_building_and_15_squares_round_its_bounds() {
		let world = town();
		let place =
			ZombieFreePlace::for_start(&world, square(12, 12), SpawnRemoval::AroundBuilding)
				.expect("the start is in a building");
		assert!(place.holds(&world, square(12, 12)));
		assert!(place.holds(&world, square(20 + 14, 10)), "14 squares past the far wall is inside");
		assert!(
			!place.holds(&world, square(20 + 15, 10)),
			"15 squares past the bounds' end is outside"
		);
		assert!(place.holds(&world, square(10 - 15, 10)));
		assert!(!place.holds(&world, square(10 - 16, 10)));
		assert!(place.holds(&world, SquarePos::new(12, 12, 3)), "every level");
	}

	#[test]
	fn with_the_option_at_2_only_the_building_is_kept_free() {
		let world = town();
		let place = ZombieFreePlace::for_start(&world, square(12, 12), SpawnRemoval::InBuilding)
			.expect("the start is in a building");
		assert!(place.holds(&world, square(12, 12)));
		assert!(place.holds(&world, square(17, 12)), "the far part of the building");
		assert!(!place.holds(&world, square(25, 12)), "the open ground round it");
		assert!(!place.holds(&world, square(41, 11)), "another building");
	}

	#[test]
	fn with_the_option_at_3_only_the_start_room_is_kept_free() {
		let world = town();
		let place = ZombieFreePlace::for_start(&world, square(12, 12), SpawnRemoval::InRoom)
			.expect("the start is in a room");
		assert!(place.holds(&world, square(12, 12)));
		assert!(place.holds(&world, square(17, 12)), "the room's other rectangle");
		assert!(!place.holds(&world, square(41, 11)), "another room");
	}

	#[test]
	fn with_the_option_at_4_or_a_start_outside_any_building_nothing_is_registered() {
		let world = town();
		assert_eq!(
			ZombieFreePlace::for_start(&world, square(12, 12), SpawnRemoval::Unrestricted),
			None
		);
		assert_eq!(
			ZombieFreePlace::for_start(&world, square(40, 40), SpawnRemoval::AroundBuilding),
			None
		);
	}
}
