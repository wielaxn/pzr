//! Positions, areas and ids: the plain values every reader of the world passes around.
//!
//! All types are ours. A [`SpriteId`] indexes the world's tile catalog and is not stable between installs or mod sets; a save
//! stores names, not ids (`docs/design/world.md` section 3.7).

use std::fmt;

use pz_data_maps::grid::{CHUNK_SQUARES, chunk_of};
pub use pz_data_maps::grid::{CellPos, ChunkPos};

/// The level a square sits on, relative to the ground: 0 is the ground, negative levels are basements (map-files C2).
pub type Level = i32;

/// A square of the world: x and y in squares, z the level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SquarePos {
	pub x: i32,
	pub y: i32,
	pub z: Level,
}

impl SquarePos {
	pub fn new(
		x: i32,
		y: i32,
		z: Level,
	) -> SquarePos {
		SquarePos {
			x,
			y,
			z,
		}
	}

	/// The chunk that holds the square (map-files C1).
	pub fn chunk(self) -> ChunkPos {
		(chunk_of(self.x), chunk_of(self.y))
	}

	/// The square's place inside its chunk.
	pub fn local(self) -> LocalPos {
		LocalPos {
			x: self.x.rem_euclid(CHUNK_SQUARES) as u8,
			y: self.y.rem_euclid(CHUNK_SQUARES) as u8,
		}
	}
}

impl From<(i32, i32, i32)> for SquarePos {
	fn from((x, y, z): (i32, i32, i32)) -> SquarePos {
		SquarePos {
			x,
			y,
			z,
		}
	}
}

impl fmt::Display for SquarePos {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		write!(f, "({}, {}, {})", self.x, self.y, self.z)
	}
}

/// A square's place inside its chunk: x and y from 0 up to but not including [`CHUNK_SQUARES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalPos {
	pub x: u8,
	pub y: u8,
}

impl LocalPos {
	/// `None` when x or y lies outside the chunk.
	pub fn new(
		x: u8,
		y: u8,
	) -> Option<LocalPos> {
		let inside = |value: u8| i32::from(value) < CHUNK_SQUARES;
		(inside(x) && inside(y)).then_some(LocalPos {
			x,
			y,
		})
	}

	/// The world position of this place in the chunk `chunk` on level `z`.
	pub fn in_chunk(
		self,
		chunk: ChunkPos,
		z: Level,
	) -> SquarePos {
		SquarePos {
			x: chunk.0 * CHUNK_SQUARES + i32::from(self.x),
			y: chunk.1 * CHUNK_SQUARES + i32::from(self.y),
			z,
		}
	}
}

/// A rectangle of squares on every level: x and y from `low` up to but not including `high`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SquareArea {
	pub low: (i32, i32),
	pub high: (i32, i32),
}

impl SquareArea {
	pub fn new(
		low: (i32, i32),
		high: (i32, i32),
	) -> SquareArea {
		SquareArea {
			low,
			high,
		}
	}

	/// The area of one square and its surroundings: `margin` squares on every side.
	pub fn around(
		x: i32,
		y: i32,
		margin: i32,
	) -> SquareArea {
		SquareArea {
			low: (x - margin, y - margin),
			high: (x + margin + 1, y + margin + 1),
		}
	}

	pub fn is_empty(&self) -> bool {
		self.high.0 <= self.low.0 || self.high.1 <= self.low.1
	}

	pub fn contains(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		(self.low.0..self.high.0).contains(&x) && (self.low.1..self.high.1).contains(&y)
	}

	/// Whether any square of the chunk is inside the area.
	pub fn touches_chunk(
		&self,
		chunk: ChunkPos,
	) -> bool {
		let side = |chunk: i32| (chunk * CHUNK_SQUARES, (chunk + 1) * CHUNK_SQUARES);
		let (x_low, x_high) = side(chunk.0);
		let (y_low, y_high) = side(chunk.1);
		!self.is_empty()
			&& self.low.0 < x_high
			&& x_low < self.high.0
			&& self.low.1 < y_high
			&& y_low < self.high.1
	}

	/// The chunks the area touches, in ascending chunk y, then chunk x (the creation order of `WorldLoad::ensure_area`).
	pub fn chunks(&self) -> impl Iterator<Item = ChunkPos> + use<> {
		let (first, last) = if self.is_empty() {
			((1, 1), (0, 0))
		} else {
			(
				(chunk_of(self.low.0), chunk_of(self.low.1)),
				(chunk_of(self.high.0 - 1), chunk_of(self.high.1 - 1)),
			)
		};
		(first.1..=last.1).flat_map(move |cy| (first.0..=last.0).map(move |cx| (cx, cy)))
	}
}

/// A rectangle of cells: `low` up to but not including `high`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRect {
	pub low: CellPos,
	pub high: CellPos,
}

/// An index in the world's tile catalog (map-files O14 sprite key).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SpriteId(pub u32);

/// The cell-based id of a room in the map files (map-files R1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RoomId(pub i64);

/// A building of the world, by its place in the world's building table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BuildingId(pub u32);

/// A counter that rises on every edit of the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WorldRevision(pub u64);

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_square_knows_its_chunk_and_its_place_in_it_also_for_negative_coordinates() {
		let square = SquarePos::new(10_694, 9_378, 0);
		assert_eq!(square.chunk(), (1_336, 1_172));
		assert_eq!(
			square.local(),
			LocalPos {
				x: 6,
				y: 2
			}
		);
		let west = SquarePos::new(-1, -9, 0);
		assert_eq!(west.chunk(), (-1, -2));
		assert_eq!(
			west.local(),
			LocalPos {
				x: 7,
				y: 7
			}
		);
		assert_eq!(west.local().in_chunk(west.chunk(), 0), west);
	}

	#[test]
	fn the_chunks_of_an_area_run_row_by_row_from_the_north_west() {
		let area = SquareArea::new((6, 7), (17, 9));
		let chunks: Vec<ChunkPos> = area.chunks().collect();
		assert_eq!(chunks, [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)]);
	}

	#[test]
	fn an_empty_area_touches_no_chunk_and_the_far_edge_is_not_inside() {
		assert_eq!(SquareArea::new((8, 8), (8, 20)).chunks().count(), 0);
		let area = SquareArea::new((0, 0), (8, 8));
		assert_eq!(area.chunks().collect::<Vec<_>>(), [(0, 0)]);
		assert!(area.contains(7, 7) && !area.contains(8, 7));
		assert!(
			area.touches_chunk((0, 0))
				&& !area.touches_chunk((1, 0))
				&& !area.touches_chunk((-1, 0))
		);
		assert_eq!(SquareArea::around(10, 20, 2), SquareArea::new((8, 18), (13, 23)));
	}

	#[test]
	fn a_place_in_a_chunk_must_be_inside_it() {
		assert!(LocalPos::new(7, 0).is_some());
		assert!(LocalPos::new(8, 0).is_none());
		assert!(LocalPos::new(0, 200).is_none());
	}
}
