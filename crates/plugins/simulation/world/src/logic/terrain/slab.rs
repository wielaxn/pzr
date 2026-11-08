//! One level of a chunk: 64 squares in four arrays, indexed `y * 8 + x` so a walk along a row is a walk through memory
//! (`docs/design/world.md` section 3.2).

use pz_data_maps::grid::CHUNK_SQUARES;

use super::arena::ListRange;
use super::flags::SquareFlags;
use crate::view::LocalPos;

/// How many squares a chunk has on one level.
pub const SQUARES_PER_LEVEL: usize = (CHUNK_SQUARES * CHUNK_SQUARES) as usize;
/// The room slot of a square that is in no room.
pub const NO_ROOM_SLOT: u16 = 0;

/// The squares of one chunk on one level.
#[derive(Debug, Clone)]
pub struct LevelSlab {
	/// One bit per square that exists, including empty ones (map-files: the squares next to a square with tiles exist too).
	exists: u64,
	flags: [SquareFlags; SQUARES_PER_LEVEL],
	/// Place in the chunk's room table plus one; [`NO_ROOM_SLOT`] for none.
	room: [u16; SQUARES_PER_LEVEL],
	range: [ListRange; SQUARES_PER_LEVEL],
}

/// A square's index in a slab.
pub fn square_index(local: LocalPos) -> usize {
	usize::from(local.y) * CHUNK_SQUARES as usize + usize::from(local.x)
}

impl LevelSlab {
	pub fn new() -> LevelSlab {
		LevelSlab {
			exists: 0,
			flags: [SquareFlags::NONE; SQUARES_PER_LEVEL],
			room: [NO_ROOM_SLOT; SQUARES_PER_LEVEL],
			range: [ListRange::EMPTY; SQUARES_PER_LEVEL],
		}
	}

	/// The squares that exist, one bit each, in index order.
	pub fn existing(&self) -> u64 {
		self.exists
	}

	pub fn exists_at(
		&self,
		index: usize,
	) -> bool {
		self.exists >> index & 1 == 1
	}

	pub fn flags_at(
		&self,
		index: usize,
	) -> SquareFlags {
		self.flags[index]
	}

	pub fn room_slot_at(
		&self,
		index: usize,
	) -> u16 {
		self.room[index]
	}

	pub fn range_at(
		&self,
		index: usize,
	) -> ListRange {
		self.range[index]
	}

	/// Makes the square exist, or replaces what is stored for it.
	pub fn set(
		&mut self,
		index: usize,
		flags: SquareFlags,
		room_slot: u16,
		range: ListRange,
	) {
		self.exists |= 1 << index;
		self.flags[index] = flags;
		self.room[index] = room_slot;
		self.range[index] = range;
	}

	pub fn set_flags(
		&mut self,
		index: usize,
		flags: SquareFlags,
	) {
		self.flags[index] = flags;
	}

	pub fn set_room_slot(
		&mut self,
		index: usize,
		slot: u16,
	) {
		self.room[index] = slot;
	}

	pub fn set_range(
		&mut self,
		index: usize,
		range: ListRange,
	) {
		self.range[index] = range;
	}
}

impl Default for LevelSlab {
	fn default() -> LevelSlab {
		LevelSlab::new()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_slab_is_904_bytes_and_a_square_index_runs_row_by_row() {
		assert_eq!(std::mem::size_of::<LevelSlab>(), 904);
		let at = |x, y| LocalPos::new(x, y).expect("inside the chunk");
		assert_eq!(square_index(at(0, 0)), 0);
		assert_eq!(square_index(at(7, 0)), 7);
		assert_eq!(square_index(at(0, 1)), 8);
		assert_eq!(square_index(at(7, 7)), 63);
	}
}
