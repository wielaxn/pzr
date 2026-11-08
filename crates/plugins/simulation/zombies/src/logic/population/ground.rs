//! Where a zombie can stand: open ground outdoors, and the squares beside a wall where a zombie sits (spec
//! `sim/zombie-population.md` P7, P12).
//!
//! An outdoor zombie stands in the middle of a square that is on the ground, is not in a room and holds nothing solid. A chunk
//! the world has not made gives no facts, so all its squares count as open: the population then still works in a world that is only
//! partly built, at the price of an occasional zombie on a tree.

use pz_core::WorldRng;
use pz_world::view::{ChunkPos, SquarePos};
use pz_world::zombie_map::CHUNK_SQUARES;
use pz_world::{SquareFlags, WorldView};

/// The ground level.
const GROUND: i32 = 0;

/// Reads the ground of a world.
#[derive(Clone, Copy)]
pub struct Ground<'w> {
	world: &'w dyn WorldView,
}

impl<'w> Ground<'w> {
	/// The ground of `world`.
	pub fn new(world: &'w dyn WorldView) -> Ground<'w> {
		Ground {
			world,
		}
	}

	/// The squares of a chunk a zombie can stand on outdoors, in row order.
	pub fn open_squares(
		&self,
		chunk: ChunkPos,
	) -> Vec<(i32, i32)> {
		squares_of_chunk(chunk).filter(|&(x, y)| self.is_open(x, y)).collect()
	}

	/// A random open square of a chunk; any square when none is open.
	pub fn pick_open_square(
		&self,
		chunk: ChunkPos,
		rng: &mut WorldRng,
	) -> (i32, i32) {
		let open = self.open_squares(chunk);
		match open.len() {
			0 => pick_any_square(chunk, rng),
			count => open[rng.below(count as u64) as usize],
		}
	}

	/// Open and outdoors: on the ground, not in a room, nothing solid on it.
	pub fn is_open(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		let pos = SquarePos::new(x, y, GROUND);
		if self.world.room_at(pos).is_some() {
			return false;
		}
		match self.world.square(pos) {
			Some(square) => !square.flags().has(SquareFlags::SOLID),
			None => !self.world.is_loaded(pos.chunk()),
		}
	}

	/// Whether a wall runs along one of the four edges of the square.
	pub fn has_wall_beside(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		let flags_at = |x: i32, y: i32| {
			self.world.square(SquarePos::new(x, y, GROUND)).map(|square| square.flags())
		};
		let has =
			|flags: Option<SquareFlags>, wall: SquareFlags| flags.is_some_and(|f| f.has(wall));
		has(flags_at(x, y), SquareFlags::NORTH_WALL)
			|| has(flags_at(x, y), SquareFlags::WEST_WALL)
			|| has(flags_at(x, y + 1), SquareFlags::NORTH_WALL)
			|| has(flags_at(x + 1, y), SquareFlags::WEST_WALL)
	}

	/// The open squares beside a wall within `reach` squares (each direction) of `(x, y)`, in row order.
	pub fn wall_squares_near(
		&self,
		x: i32,
		y: i32,
		reach: i32,
	) -> Vec<(i32, i32)> {
		let mut found = Vec::new();
		for near_y in (y - reach)..=(y + reach) {
			for near_x in (x - reach)..=(x + reach) {
				if self.is_open(near_x, near_y) && self.has_wall_beside(near_x, near_y) {
					found.push((near_x, near_y));
				}
			}
		}
		found
	}

	/// The room squares of a chunk on one level of a room's rectangles, for room zombies.
	pub fn is_room_square(
		&self,
		x: i32,
		y: i32,
		level: i32,
	) -> bool {
		self.world.room_at(SquarePos::new(x, y, level)).is_some()
	}
}

/// The squares of a chunk, row by row.
pub fn squares_of_chunk(chunk: ChunkPos) -> impl Iterator<Item = (i32, i32)> {
	let (x0, y0) = (chunk.0 * CHUNK_SQUARES, chunk.1 * CHUNK_SQUARES);
	(0..CHUNK_SQUARES).flat_map(move |dy| (0..CHUNK_SQUARES).map(move |dx| (x0 + dx, y0 + dy)))
}

fn pick_any_square(
	chunk: ChunkPos,
	rng: &mut WorldRng,
) -> (i32, i32) {
	let side = CHUNK_SQUARES as u64;
	let local = rng.below(side * side) as i32;
	(
		chunk.0 * CHUNK_SQUARES + local % CHUNK_SQUARES,
		chunk.1 * CHUNK_SQUARES + local / CHUNK_SQUARES,
	)
}
