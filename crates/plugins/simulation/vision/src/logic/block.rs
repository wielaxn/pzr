//! A block of squares read from the world once: what the line rules walk over.
//!
//! Building the block is the only place that touches the world view; the rules then read plain values, so a line costs a few
//! array lookups and the same code serves the client's 29 by 29 box, the server's 96 by 96 block and a zombie's single line.

use std::ops::RangeInclusive;

use pz_world::{Level, SquareArea, SquarePos, WorldView};

use crate::logic::objects::SightSquare;

/// Where a line walk finds the squares it steps over: a block read up front ([`SightBlock`]), or squares read when a line first needs
/// them ([`crate::logic::LazyBlock`]). A position the source does not hold reads as absent.
pub trait SightSquares {
	/// The square at a position, when the source holds one there.
	fn square(
		&self,
		pos: SquarePos,
	) -> Option<&SightSquare>;
}

impl<T: SightSquares + ?Sized> SightSquares for &T {
	fn square(
		&self,
		pos: SquarePos,
	) -> Option<&SightSquare> {
		(**self).square(pos)
	}
}

impl SightSquares for SightBlock {
	fn square(
		&self,
		pos: SquarePos,
	) -> Option<&SightSquare> {
		SightBlock::square(self, pos)
	}
}

/// Where the squares of an area on some levels sit in a flat list: one slot per square and level, row by row.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BlockLayout {
	area: SquareArea,
	lowest_level: Level,
	level_count: usize,
}

impl BlockLayout {
	pub(crate) fn new(
		area: SquareArea,
		levels: RangeInclusive<Level>,
	) -> BlockLayout {
		let (lowest, highest) = (*levels.start(), *levels.end());
		let level_count = if highest < lowest {
			0
		} else {
			(highest - lowest + 1) as usize
		};
		BlockLayout {
			area,
			lowest_level: lowest,
			level_count,
		}
	}

	pub(crate) fn area(&self) -> SquareArea {
		self.area
	}

	/// The levels the layout holds.
	pub(crate) fn levels(&self) -> std::ops::Range<Level> {
		self.lowest_level..self.lowest_level + self.level_count as Level
	}

	/// How many slots the layout needs.
	pub(crate) fn slot_count(&self) -> usize {
		let width = (self.area.high.0 - self.area.low.0).max(0) as usize;
		let height = (self.area.high.1 - self.area.low.1).max(0) as usize;
		width * height * self.level_count
	}

	/// The slot of a position; `None` outside the area and the levels.
	pub(crate) fn slot(
		&self,
		pos: SquarePos,
	) -> Option<usize> {
		if !self.area.contains(pos.x, pos.y) {
			return None;
		}
		let level = usize::try_from(pos.z - self.lowest_level).ok()?;
		if level >= self.level_count {
			return None;
		}
		let width = (self.area.high.0 - self.area.low.0) as usize;
		let height = (self.area.high.1 - self.area.low.1) as usize;
		let column = (pos.x - self.area.low.0) as usize;
		let row = (pos.y - self.area.low.1) as usize;
		Some((level * height + row) * width + column)
	}
}

/// The squares of an area on some levels. A position outside the block, or without a square, reads as absent.
#[derive(Debug, Clone)]
pub struct SightBlock {
	layout: BlockLayout,
	squares: Vec<Option<SightSquare>>,
}

impl SightBlock {
	/// Reads the squares of `area` on `levels` from a world. Chunks that are not loaded read as absent squares.
	pub fn read(
		world: &dyn WorldView,
		area: SquareArea,
		levels: RangeInclusive<Level>,
	) -> SightBlock {
		let mut block = SightBlock::empty(area, levels);
		for chunk_pos in area.chunks() {
			let Some(chunk) = world.chunk(chunk_pos) else {
				continue;
			};
			for z in block.layout.levels() {
				for square in chunk.squares(z) {
					let pos = square.pos();
					if let Some(slot) = block.layout.slot(pos) {
						block.squares[slot] = Some(SightSquare::of_square(world, square));
					}
				}
			}
		}
		block
	}

	/// A block with no squares: the start of one made by hand.
	pub fn empty(
		area: SquareArea,
		levels: RangeInclusive<Level>,
	) -> SightBlock {
		let layout = BlockLayout::new(area, levels);
		SightBlock {
			layout,
			squares: vec![None; layout.slot_count()],
		}
	}

	/// Puts a square into a block made by hand (the square's own position says where).
	pub fn insert(
		&mut self,
		square: SightSquare,
	) {
		if let Some(slot) = self.layout.slot(square.pos) {
			self.squares[slot] = Some(square);
		}
	}

	/// The square at a position, when the block holds one there.
	pub fn square(
		&self,
		pos: SquarePos,
	) -> Option<&SightSquare> {
		self.squares[self.layout.slot(pos)?].as_ref()
	}

	/// The area the block covers.
	pub fn area(&self) -> SquareArea {
		self.layout.area()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_world::SquareFlags;

	#[test]
	fn a_block_returns_the_squares_put_in_and_nothing_outside_its_area_or_levels() {
		let area = SquareArea::new((10, 20), (14, 24));
		let mut block = SightBlock::empty(area, 0..=1);
		let at = SquarePos::new(11, 22, 1);
		block.insert(SightSquare::new(at, SquareFlags::SOLID, Vec::new()));
		assert_eq!(block.square(at).map(|square| square.pos), Some(at));
		assert!(block.square(SquarePos::new(11, 22, 0)).is_none());
		assert!(block.square(SquarePos::new(14, 22, 1)).is_none());
		assert!(block.square(SquarePos::new(11, 22, 2)).is_none());
		assert!(block.square(SquarePos::new(11, 22, -1)).is_none());
		// Outside the area nothing is stored and nothing panics.
		block.insert(SightSquare::new(SquarePos::new(0, 0, 0), SquareFlags::NONE, Vec::new()));
	}
}
