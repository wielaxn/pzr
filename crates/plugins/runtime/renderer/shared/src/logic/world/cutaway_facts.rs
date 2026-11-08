//! The facts of the world's squares that the cut-away rules read: walls, rooms, buildings (spec `spec/render/cutaway.md` Terms).
//!
//! The wall terms are the world's `SquareFlags`, worked out once when the square was made; nothing here looks at sprite names.

use std::sync::Arc;

use pz_world::{ChunkPos, RoomId, SquareFlags, SquarePos};

use super::RenderWorld;
use super::cutaway::runs::CHUNK_SQUARES;
use super::cutaway::{BuildingRect, ChunkFacts, MAP_LEVELS, SquareFacts, WallPieces};

/// Terms: the wall pieces of a square, from the flag word the world keeps for it.
fn wall_pieces(flags: SquareFlags) -> WallPieces {
	WallPieces {
		north_wall_like: flags.has(SquareFlags::NORTH_WALL_LIKE),
		west_wall_like: flags.has(SquareFlags::WEST_WALL_LIKE),
		corner_post: flags.has(SquareFlags::CORNER_POST),
	}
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
		self.read_world_square(x, y, z)
	}

	/// The facts of the squares of a chunk on the levels 0 to 2: kept from picture to picture when this world keeps its squares; `None`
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
		for z in 0..MAP_LEVELS {
			for local_y in 0..CHUNK_SQUARES {
				for local_x in 0..CHUNK_SQUARES {
					let (x, y) =
						(chunk.0 * CHUNK_SQUARES + local_x, chunk.1 * CHUNK_SQUARES + local_y);
					if let Some(square) = self.read_world_square(x, y, z) {
						facts.set((local_x, local_y, z), square.facts);
					}
				}
			}
		}
		facts
	}

	fn read_world_square(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<WorldSquare> {
		let square = self.view().square(SquarePos::new(x, y, z))?;
		let (room, building) = self.room_and_building(square.room());
		Some(WorldSquare {
			facts: SquareFacts {
				object_count: square.object_count(),
				room: room.map(|room| room.0),
				building,
				walls: wall_pieces(square.flags()),
			},
		})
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
