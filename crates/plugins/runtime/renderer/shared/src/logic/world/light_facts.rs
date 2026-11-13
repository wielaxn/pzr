//! What the light rules read of a chunk's squares on one level: which squares exist, which are open to the sky, and what the edge to the square
//! east and the one south of each lets through. Worked out once per revision of the chunk and of the chunks beside it, so a picture reads
//! them as arrays (`lighting-grid.md` LG2, LG7).

use std::sync::{Arc, Mutex};

use pz_light::EdgeLight;
use pz_vision::{DiagonalTest, EdgePassage, SightSquares, StepRules};
use pz_world::{ChunkPos, Level, SquareArea, SquareFlags, SquarePos, WorldView};

use super::RenderWorld;
use super::light_lamps::{LampFact, read_chunk_lamps};
use super::player_sight::level_sight_squares;
use crate::fast_hash::FastMap;

/// The edge of a chunk in squares.
const CHUNK_SIDE: i32 = 8;
/// How many levels above a square are looked at for a roof or a floor over it.
const LEVELS_SEARCHED_ABOVE: Level = 7;
const SQUARES_PER_CHUNK: usize = (CHUNK_SIDE * CHUNK_SIDE) as usize;

/// The light facts of the 64 squares of one chunk level, by local place `y * 8 + x`.
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkLightFacts {
	present: u64,
	open: u64,
	/// The squares that have a floor of their own (a solid floor object): what lies on a square without one is in the air.
	floor: u64,
	east: [EdgeLight; SQUARES_PER_CHUNK],
	south: [EdgeLight; SQUARES_PER_CHUNK],
	/// The room of each square, as the map gives it; `NO_ROOM` where it has none.
	room: [i64; SQUARES_PER_CHUNK],
	/// The objects of the chunk that give light or switch a room's light.
	lamps: Vec<LampFact>,
}

/// The room of a square that is in none.
pub const NO_ROOM: i64 = -1;

impl ChunkLightFacts {
	/// A chunk that has no squares on the level.
	pub fn empty() -> ChunkLightFacts {
		ChunkLightFacts {
			present: 0,
			open: 0,
			floor: 0,
			east: [EdgeLight::Stopped; SQUARES_PER_CHUNK],
			south: [EdgeLight::Stopped; SQUARES_PER_CHUNK],
			room: [NO_ROOM; SQUARES_PER_CHUNK],
			lamps: Vec::new(),
		}
	}

	/// The room of the square at the local place, as the map gives it.
	pub fn room(
		&self,
		column: i32,
		row: i32,
	) -> Option<i64> {
		Some(self.room[slot(column, row)]).filter(|&id| id != NO_ROOM)
	}

	/// The objects of the chunk that give light or switch a room's light.
	pub fn lamps(&self) -> &[LampFact] {
		&self.lamps
	}

	/// Whether the world has the square at the local place (column, row).
	pub fn is_present(
		&self,
		column: i32,
		row: i32,
	) -> bool {
		self.present >> slot(column, row) & 1 == 1
	}

	/// Whether the square is open to the sky.
	pub fn is_open(
		&self,
		column: i32,
		row: i32,
	) -> bool {
		self.open >> slot(column, row) & 1 == 1
	}

	/// Whether the square has a floor of its own.
	pub fn has_floor(
		&self,
		column: i32,
		row: i32,
	) -> bool {
		self.floor >> slot(column, row) & 1 == 1
	}

	/// How light crosses from the square to the one east of it.
	pub fn east(
		&self,
		column: i32,
		row: i32,
	) -> EdgeLight {
		self.east[slot(column, row)]
	}

	/// How light crosses from the square to the one south of it.
	pub fn south(
		&self,
		column: i32,
		row: i32,
	) -> EdgeLight {
		self.south[slot(column, row)]
	}
}

fn slot(
	column: i32,
	row: i32,
) -> usize {
	(row * CHUNK_SIDE + column) as usize
}

/// The light facts of a chunk level, worked out from the world.
fn read_chunk_light_facts(
	world: &RenderWorld<'_>,
	chunk: ChunkPos,
	level: Level,
) -> ChunkLightFacts {
	let view = world.view();
	let low = (chunk.0 * CHUNK_SIDE, chunk.1 * CHUNK_SIDE);
	// one square more to the east and the south: the edges of the last column and row lead into the next chunks
	let area = SquareArea::new(low, (low.0 + CHUNK_SIDE + 1, low.1 + CHUNK_SIDE + 1));
	let sights = level_sight_squares(world, area, level);
	let rules = StepRules::new(&sights, DiagonalTest::BothSides, false);
	let mut facts = ChunkLightFacts::empty();
	for row in 0..CHUNK_SIDE {
		for column in 0..CHUNK_SIDE {
			let pos = SquarePos::new(low.0 + column, low.1 + row, level);
			let Some(here) = sights.square(pos) else {
				continue;
			};
			let place = slot(column, row);
			facts.present |= 1 << place;
			if here.flags.has(SquareFlags::SOLID_FLOOR) {
				facts.floor |= 1 << place;
			}
			let room = view.room_at(pos);
			facts.room[place] = room.map_or(NO_ROOM, |room| room.id);
			if room.is_none() && !has_a_floor_over_it(view, pos) {
				facts.open |= 1 << place;
			}
			let edge_to = |dx: i32, dy: i32| {
				sights
					.square(SquarePos::new(pos.x + dx, pos.y + dy, level))
					.map_or(EdgeLight::Stopped, |there| {
						edge_light(rules.light_passage(here, there))
					})
			};
			facts.east[place] = edge_to(1, 0);
			facts.south[place] = edge_to(0, 1);
		}
	}
	facts.lamps = read_chunk_lamps(world, chunk, level);
	facts
}

fn edge_light(passage: EdgePassage) -> EdgeLight {
	match passage {
		EdgePassage::Stopped => EdgeLight::Stopped,
		EdgePassage::ShutCurtain => EdgeLight::ThroughShutCurtain,
		EdgePassage::Open(_) => EdgeLight::Passes,
	}
}

/// Whether a floor lies over the square on any of the levels above: a roof, a porch or an upper storey.
fn has_a_floor_over_it(
	view: &dyn WorldView,
	pos: SquarePos,
) -> bool {
	(1..=LEVELS_SEARCHED_ABOVE).any(|above| {
		view.square(SquarePos::new(pos.x, pos.y, pos.z + above))
			.is_some_and(|square| square.flags().has(SquareFlags::SOLID_FLOOR))
	})
}

/// The revisions a chunk's light facts were made from: the chunk's own and those of the chunks east and south of it (the edges of its last
/// column and row read the squares there). `None` for a chunk that is not loaded.
type Revisions = [Option<u32>; 3];

fn revisions_of(
	view: &dyn WorldView,
	chunk: ChunkPos,
) -> Revisions {
	[chunk, (chunk.0 + 1, chunk.1), (chunk.0, chunk.1 + 1)]
		.map(|pos| view.chunk(pos).map(|loaded| loaded.revision()))
}

/// The light facts of a chunk level with the revisions they were made from.
type KeptFacts = (Revisions, Arc<ChunkLightFacts>);

/// The light facts of the chunks seen so far, by chunk and level, each valid for the revisions it was made from.
#[derive(Default)]
pub struct LightFactsCache {
	chunks: Mutex<FastMap<(ChunkPos, Level), KeptFacts>>,
}

impl LightFactsCache {
	fn facts(
		&self,
		world: &RenderWorld<'_>,
		chunk: ChunkPos,
		level: Level,
	) -> Arc<ChunkLightFacts> {
		let revisions = revisions_of(world.view(), chunk);
		if let Some((kept, facts)) =
			self.chunks.lock().expect("one picture at a time").get(&(chunk, level))
			&& *kept == revisions
		{
			return facts.clone();
		}
		let facts = Arc::new(read_chunk_light_facts(world, chunk, level));
		self.chunks
			.lock()
			.expect("one picture at a time")
			.insert((chunk, level), (revisions, facts.clone()));
		facts
	}
}

impl RenderWorld<'_> {
	/// The light facts of a chunk level: kept from picture to picture when the world keeps its squares, else read afresh. A chunk that is not
	/// loaded has none of its squares.
	pub fn chunk_light_facts(
		&self,
		chunk: ChunkPos,
		level: Level,
	) -> Arc<ChunkLightFacts> {
		if self.view().chunk(chunk).is_none() {
			return Arc::new(ChunkLightFacts::empty());
		}
		match self.facts_cache() {
			Some(cache) => cache.light.facts(self, chunk, level),
			None => Arc::new(read_chunk_light_facts(self, chunk, level)),
		}
	}
}
