//! The facts of the world's squares that the cut-away rules read: walls, rooms, buildings (spec `spec/render/cutaway.md` Terms).
//!
//! The wall terms are the world's `SquareFlags`, worked out once when the square was made; nothing here looks at sprite names.

use std::sync::Arc;

use pz_world::{ChunkPos, RoomId, SquareFlags, SquarePos};

use super::RenderWorld;
use super::cutaway::runs::CHUNK_SQUARES;
use super::cutaway::{
	BuildingRect, ChunkFacts, HIGHEST_LEVEL, LOWEST_LEVEL, RoofRoom, SquareFacts, WallPieces,
};

/// Terms: the wall pieces of a square, from the flag word the world keeps for it.
fn wall_pieces(flags: SquareFlags) -> WallPieces {
	WallPieces {
		north_wall_like: flags.has(SquareFlags::NORTH_WALL_LIKE),
		west_wall_like: flags.has(SquareFlags::WEST_WALL_LIKE),
		corner_post: flags.has(SquareFlags::CORNER_POST),
	}
}

/// C28: a building's rectangle is grown by this many squares on every side for its roof rooms.
const ROOF_ROOM_MARGIN: i32 = 1;
/// C28: roof rooms are on the levels above the ground.
const FIRST_ROOF_LEVEL: i32 = 1;

/// C28: the roof room of a square above the ground that has no room and a solid floor: the first building whose rectangle grown by one holds it.
fn roof_room_of(
	buildings: &[BuildingRect],
	(x, y, z): (i32, i32, i32),
) -> Option<RoofRoom> {
	if z < FIRST_ROOF_LEVEL {
		return None;
	}
	buildings
		.iter()
		.find(|&&(bx, by, bw, bh)| {
			(bx - ROOF_ROOM_MARGIN..bx + bw + ROOF_ROOM_MARGIN).contains(&x)
				&& (by - ROOF_ROOM_MARGIN..by + bh + ROOF_ROOM_MARGIN).contains(&y)
		})
		.map(|&building| RoofRoom::of_building(building, z))
}

/// The facts of one square without what the player sees of it.
#[derive(Debug, Clone, Default)]
pub struct WorldSquare {
	pub facts: SquareFacts,
}

impl RenderWorld<'_> {
	/// The cut-away and sight facts of the square at (x, y, z); `None` when the square does not exist. Read afresh every time.
	pub fn world_square(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<WorldSquare> {
		let buildings = self.buildings_reaching((x, y), (x + 1, y + 1));
		self.read_world_square(x, y, z, &buildings)
	}

	/// The facts of the squares of a chunk on the levels -1 to 4: kept from picture to picture when this world keeps its squares; `None`
	/// when the chunk is not loaded.
	pub fn chunk_facts(
		&self,
		chunk: ChunkPos,
	) -> Option<Arc<ChunkFacts>> {
		match self.facts_cache() {
			Some(cache) => cache.chunk_facts(self.view(), chunk, || self.read_chunk_facts(chunk)),
			None => {
				self.view().chunk(chunk)?;
				Some(Arc::new(self.read_chunk_facts(chunk)))
			}
		}
	}

	fn read_chunk_facts(
		&self,
		chunk: ChunkPos,
	) -> ChunkFacts {
		let mut facts = ChunkFacts::default();
		let low = (chunk.0 * CHUNK_SQUARES, chunk.1 * CHUNK_SQUARES);
		let buildings =
			self.buildings_reaching(low, (low.0 + CHUNK_SQUARES, low.1 + CHUNK_SQUARES));
		for z in LOWEST_LEVEL..=HIGHEST_LEVEL {
			for local_y in 0..CHUNK_SQUARES {
				for local_x in 0..CHUNK_SQUARES {
					let (x, y) =
						(chunk.0 * CHUNK_SQUARES + local_x, chunk.1 * CHUNK_SQUARES + local_y);
					if let Some(square) = self.read_world_square(x, y, z, &buildings) {
						facts.set((local_x, local_y, z), square.facts);
					}
				}
			}
		}
		facts
	}

	/// The facts of a square; `buildings` are the buildings whose grown rectangle may hold it (for its roof room).
	fn read_world_square(
		&self,
		x: i32,
		y: i32,
		z: i32,
		buildings: &[BuildingRect],
	) -> Option<WorldSquare> {
		let square = self.view().square(SquarePos::new(x, y, z))?;
		let (room, building) = self.room_and_building(square.room());
		let roof_room = if room.is_none() && square.flags().has(SquareFlags::SOLID_FLOOR) {
			roof_room_of(buildings, (x, y, z))
		} else {
			None
		};
		Some(WorldSquare {
			facts: SquareFacts {
				object_count: square.object_count(),
				room: room.map(|room| room.0),
				building,
				walls: wall_pieces(square.flags()),
				roof_room,
			},
		})
	}

	/// The buildings whose rectangle grown by one overlaps the squares from `low` up to but not including `high`.
	fn buildings_reaching(
		&self,
		low: (i32, i32),
		high: (i32, i32),
	) -> Vec<BuildingRect> {
		let view = self.view();
		view.listed_buildings()
			.map(|id| view.building(id).bounds)
			.map(|bounds| (bounds.x, bounds.y, bounds.x2 - bounds.x, bounds.y2 - bounds.y))
			.filter(|&(bx, by, bw, bh)| {
				bx - ROOF_ROOM_MARGIN < high.0
					&& bx + bw + ROOF_ROOM_MARGIN > low.0
					&& by - ROOF_ROOM_MARGIN < high.1
					&& by + bh + ROOF_ROOM_MARGIN > low.1
			})
			.collect()
	}

	/// The room of a square and the rectangle of the room's building.
	fn room_and_building(
		&self,
		room: Option<RoomId>,
	) -> (Option<RoomId>, Option<BuildingRect>) {
		let view = self.view();
		let Some(room) = room else {
			return (None, None);
		};
		let building = view.building_of_room(room).map(|id| {
			let bounds = view.building(id).bounds;
			(bounds.x, bounds.y, bounds.x2 - bounds.x, bounds.y2 - bounds.y)
		});
		(Some(room), building)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const HOUSE: BuildingRect = (10, 20, 4, 3);
	const NEIGHBOUR: BuildingRect = (30, 20, 4, 3);

	fn room_at(
		buildings: &[BuildingRect],
		place: (i32, i32, i32),
	) -> Option<RoofRoom> {
		roof_room_of(buildings, place)
	}

	#[test]
	fn a_square_over_the_building_or_in_the_ring_of_one_square_round_it_is_a_roof_room() {
		let buildings = [HOUSE];
		for place in [(10, 20, 1), (13, 22, 1), (9, 19, 1), (14, 23, 1)] {
			assert!(room_at(&buildings, place).is_some(), "{place:?}");
		}
		for place in [(8, 20, 1), (15, 20, 1), (10, 18, 1), (10, 24, 1)] {
			assert!(room_at(&buildings, place).is_none(), "{place:?}");
		}
	}

	#[test]
	fn there_is_no_roof_room_on_the_ground_or_below() {
		let buildings = [HOUSE];
		assert!(room_at(&buildings, (11, 21, 0)).is_none());
		assert!(room_at(&buildings, (11, 21, -1)).is_none());
	}

	#[test]
	fn every_square_of_one_building_and_level_is_the_same_room_and_levels_and_buildings_differ() {
		let buildings = [HOUSE, NEIGHBOUR];
		let key = |place| room_at(&buildings, place).map(|roof| roof.room);
		assert_eq!(key((10, 20, 2)), key((13, 22, 2)));
		assert_ne!(key((10, 20, 2)), key((10, 20, 3)));
		assert_ne!(key((10, 20, 2)), key((30, 20, 2)));
		assert!(
			key((10, 20, 2)).is_some_and(|room| room < 0),
			"no room of the map has a negative id"
		);
	}

	#[test]
	fn a_roof_room_names_its_building() {
		let roof = room_at(&[HOUSE, NEIGHBOUR], (31, 21, 1)).expect("a roof room");
		assert_eq!(roof.building, NEIGHBOUR);
	}
}
