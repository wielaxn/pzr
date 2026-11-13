//! The squares the line-of-sight rules walk over, kept from picture to picture.
//!
//! A square is read into the form the line rules use ([`SightSquare`]) once per revision of its chunk, when a line first steps on its
//! chunk; a picture's block of squares is then only the list of the chunks of its area, so the player's sight costs the lines the
//! cut-away rules ask for and nothing for the squares nobody asks about.

use std::ops::RangeInclusive;
use std::sync::Arc;
use std::sync::Mutex;

use pz_vision::{SightSquare, SightSquares};
use pz_world::{ChunkPos, Level, SquareArea, SquarePos, WorldView};

use crate::fast_hash::FastMap;

/// The edge of a chunk in squares.
const CHUNK_SIDE: i32 = 8;

/// The sight squares of one level of one chunk, row by row, valid for one revision of the chunk.
struct ChunkSights {
	revision: u32,
	squares: Vec<Option<SightSquare>>,
}

impl ChunkSights {
	fn read(
		view: &dyn WorldView,
		chunk: ChunkPos,
		level: Level,
	) -> Option<ChunkSights> {
		let loaded = view.chunk(chunk)?;
		let mut squares = vec![None; (CHUNK_SIDE * CHUNK_SIDE) as usize];
		for square in loaded.squares(level) {
			let local = square.pos().local();
			squares[slot_in_chunk(local.x, local.y)] = Some(SightSquare::of_square(view, square));
		}
		Some(ChunkSights {
			revision: loaded.revision(),
			squares,
		})
	}
}

fn slot_in_chunk(
	x: u8,
	y: u8,
) -> usize {
	usize::from(y) * CHUNK_SIDE as usize + usize::from(x)
}

/// The sight squares of the chunks seen so far, by chunk and level.
#[derive(Default)]
pub struct SightSquareCache {
	chunks: Mutex<FastMap<(ChunkPos, Level), Arc<ChunkSights>>>,
}

impl SightSquareCache {
	/// The block of squares of `area` on `level`: the kept chunks, read again where a chunk was edited. A chunk that is not loaded is
	/// absent and never kept (it may be made later).
	pub fn block(
		&self,
		view: &dyn WorldView,
		area: SquareArea,
		level: Level,
	) -> CachedSightBlock {
		let low = SquarePos::new(area.low.0, area.low.1, level).chunk();
		let high = SquarePos::new(area.high.0 - 1, area.high.1 - 1, level).chunk();
		let width = (high.0 - low.0 + 1).max(0);
		let mut chunks = Vec::with_capacity((width * (high.1 - low.1 + 1).max(0)) as usize);
		for chunk_y in low.1..=high.1 {
			for chunk_x in low.0..=high.0 {
				chunks.push(self.chunk((chunk_x, chunk_y), level, view));
			}
		}
		CachedSightBlock {
			area,
			level,
			first_chunk: low,
			chunks_wide: width,
			chunks,
		}
	}

	/// The squares of `area` on each of `levels`, for lines that run between levels (V35).
	pub fn levels(
		&self,
		view: &dyn WorldView,
		area: SquareArea,
		levels: RangeInclusive<Level>,
	) -> CachedSightLevels {
		CachedSightLevels {
			blocks: Arc::new(levels.map(|level| self.block(view, area, level)).collect()),
		}
	}

	fn chunk(
		&self,
		pos: ChunkPos,
		level: Level,
		view: &dyn WorldView,
	) -> Option<Arc<ChunkSights>> {
		let loaded = view.chunk(pos)?;
		let revision = loaded.revision();
		if let Some(kept) = self.chunks.lock().expect("one picture at a time").get(&(pos, level))
			&& kept.revision == revision
		{
			return Some(kept.clone());
		}
		let read = Arc::new(ChunkSights::read(view, pos, level)?);
		self.chunks.lock().expect("one picture at a time").insert((pos, level), read.clone());
		Some(read)
	}
}

/// The squares of an area on one level, as the chunks of the cache hold them. It owns its chunks, so it outlives the picture's borrows.
pub struct CachedSightBlock {
	area: SquareArea,
	level: Level,
	first_chunk: ChunkPos,
	chunks_wide: i32,
	chunks: Vec<Option<Arc<ChunkSights>>>,
}

impl SightSquares for CachedSightBlock {
	fn square(
		&self,
		pos: SquarePos,
	) -> Option<&SightSquare> {
		if pos.z != self.level || !self.area.contains(pos.x, pos.y) {
			return None;
		}
		let (chunk_x, chunk_y) = pos.chunk();
		let index =
			(chunk_y - self.first_chunk.1) * self.chunks_wide + (chunk_x - self.first_chunk.0);
		let chunk = self.chunks.get(usize::try_from(index).ok()?)?.as_ref()?;
		let local = pos.local();
		chunk.squares[slot_in_chunk(local.x, local.y)].as_ref()
	}
}

/// The squares of an area on several levels: one block per level. Cloning shares the blocks.
#[derive(Clone)]
pub struct CachedSightLevels {
	blocks: Arc<Vec<CachedSightBlock>>,
}

impl SightSquares for CachedSightLevels {
	fn square(
		&self,
		pos: SquarePos,
	) -> Option<&SightSquare> {
		self.blocks.iter().find(|block| block.level == pos.z)?.square(pos)
	}
}
