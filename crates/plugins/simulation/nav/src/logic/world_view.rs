//! The path finder's view of the real world: [`WorldNavView`] answers [`NavView`] from a `pz-world` [`WorldView`], and
//! [`NavCache`] keeps what it worked out between requests.
//!
//! A chunk's squares are turned into [`NavSquare`]s once per level, the first time one of them is asked for, and kept until the
//! chunk is edited: every edit raises the chunk's revision, and an entry made at another revision is made again. A chunk that is
//! not loaded answers `None` and is not remembered (loading a chunk does not raise any revision, so a later request must see it).
//! The link from an upper landing down to a stairs below reads the squares of the level underneath, so it is worked out for each
//! question and never cached.

use std::cell::RefCell;
use std::collections::HashMap;

use pz_world::view::{ChunkPos, Level, SquarePos};
use pz_world::{ChunkRef, WorldView};

use crate::logic::chunk_hash::ChunkKeyBuild;
use crate::logic::view::{NavSquare, NavView, Stairs, VehicleHull};
use crate::logic::world_square::{nav_square_of, stairs_down_link};

/// Squares along a side of a chunk.
const CHUNK_SIDE: usize = 8;
/// Squares in the slab of one level of a chunk.
const SQUARES_PER_SLAB: usize = CHUNK_SIDE * CHUNK_SIDE;

/// The path finder's squares of one level of one chunk, made at a chunk revision.
struct SlabEntry {
	revision: u32,
	squares: [Option<NavSquare>; SQUARES_PER_SLAB],
}

/// What a [`WorldNavView`] has worked out, kept between requests. It belongs to the caller (the path service), so a view can be
/// made for each request without starting over.
#[derive(Default)]
pub struct NavCache {
	slabs: HashMap<(ChunkPos, Level), SlabEntry, ChunkKeyBuild>,
}

impl NavCache {
	/// An empty cache.
	pub fn new() -> NavCache {
		NavCache::default()
	}

	/// How many chunk levels are kept.
	pub fn len(&self) -> usize {
		self.slabs.len()
	}

	/// Whether nothing is kept.
	pub fn is_empty(&self) -> bool {
		self.slabs.is_empty()
	}

	/// Forgets everything (a different world is going to be read).
	pub fn clear(&mut self) {
		self.slabs.clear();
	}

	/// A view of `world` that reads and fills this cache.
	pub fn view<'w>(
		&'w mut self,
		world: &'w dyn WorldView,
	) -> WorldNavView<'w> {
		WorldNavView {
			world,
			cache: RefCell::new(self),
		}
	}

	/// The slab of a chunk level at the chunk's current revision, made again when the chunk has been edited since.
	fn slab(
		&mut self,
		world: &dyn WorldView,
		chunk: &ChunkRef<'_>,
		level: Level,
	) -> &SlabEntry {
		let revision = chunk.revision();
		let entry = self.slabs.entry((chunk.pos(), level)).or_insert_with(|| SlabEntry {
			revision,
			squares: slab_squares(world, chunk, level),
		});
		if entry.revision != revision {
			*entry = SlabEntry {
				revision,
				squares: slab_squares(world, chunk, level),
			};
		}
		entry
	}
}

fn slab_squares(
	world: &dyn WorldView,
	chunk: &ChunkRef<'_>,
	level: Level,
) -> [Option<NavSquare>; SQUARES_PER_SLAB] {
	let mut squares = [None; SQUARES_PER_SLAB];
	for square in chunk.squares(level) {
		let local = square.pos().local();
		squares[slab_index(local.x, local.y)] = Some(nav_square_of(world, square));
	}
	squares
}

fn slab_index(
	x: u8,
	y: u8,
) -> usize {
	usize::from(y) * CHUNK_SIDE + usize::from(x)
}

/// A [`NavView`] over a real world.
pub struct WorldNavView<'w> {
	world: &'w dyn WorldView,
	cache: RefCell<&'w mut NavCache>,
}

impl WorldNavView<'_> {
	// pzr:dev D021 the link down a stairs and the choice among equal routes differ from the original on some routes (nav_paths lists them)
	/// The link down to the top of a stairs on the level below, when this square is the landing above it.
	fn down_link(
		&self,
		pos: SquarePos,
		chunk: &ChunkRef<'_>,
	) -> Option<(i8, i8)> {
		if *chunk.levels().start() >= pos.z {
			return None;
		}
		let below = pos.z - 1;
		let east = self.world.square(SquarePos::new(pos.x + 1, pos.y, below));
		let south = self.world.square(SquarePos::new(pos.x, pos.y + 1, below));
		stairs_down_link(self.world, east, south)
	}
}

impl NavView for WorldNavView<'_> {
	fn nav_square(
		&self,
		pos: SquarePos,
	) -> Option<NavSquare> {
		let chunk = self.world.chunk(pos.chunk())?;
		let local = pos.local();
		let mut cache = self.cache.borrow_mut();
		let mut square =
			cache.slab(self.world, &chunk, pos.z).squares[slab_index(local.x, local.y)]?;
		if let Some(down) = self.down_link(pos, &chunk) {
			square.stairs = Stairs {
				down: Some(down),
				..square.stairs
			};
		}
		Some(square)
	}

	fn vehicle_hulls(
		&self,
		_low: (i32, i32),
		_high: (i32, i32),
		_out: &mut Vec<VehicleHull>,
	) {
	}
}
