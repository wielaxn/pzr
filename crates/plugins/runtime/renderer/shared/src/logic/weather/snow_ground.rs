//! The snow on the ground (spec weather-draw.md WD10, ledger `render.weather.snowground.001`): which squares carry a full snow tile for a
//! snow target, and which edge tile a square without one is given from its four neighbours.
//!
//! The 48 tiles `e_newsnow_ground_1_0` to `_47` are read from their pictures: 0 to 3 the enclosed tile (snow on all four sides), 4 to 15 snow on
//! three sides (three variants of four), 16 to 27 snow on two adjacent sides, 28 to 39 one strip, 40 to 47 the full tile.

/// The tile name prefix of the snow tiles.
pub const SNOW_TILE_PREFIX: &str = "e_newsnow_ground_1_";
const FULL_TILES: u32 = 8;
const FIRST_FULL: u32 = 40;
const FIRST_STRIP: u32 = 28;
const FIRST_CORNER: u32 = 16;
const FIRST_COVE: u32 = 4;
const VARIANTS: u32 = 3;
const SIDES: usize = 4;

/// The four sides of a floor diamond, with the neighbour each one faces: north-east `(x, y - 1)`, south-east `(x + 1, y)`, south-west
/// `(x, y + 1)`, north-west `(x - 1, y)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
	NorthEast,
	SouthEast,
	SouthWest,
	NorthWest,
}

impl Side {
	pub const ALL: [Side; SIDES] =
		[Side::NorthEast, Side::SouthEast, Side::SouthWest, Side::NorthWest];

	/// The offset of the neighbour on this side.
	pub fn neighbour(self) -> (i32, i32) {
		match self {
			Side::NorthEast => (0, -1),
			Side::SouthEast => (1, 0),
			Side::SouthWest => (0, 1),
			Side::NorthWest => (-1, 0),
		}
	}

	fn index(self) -> usize {
		self as usize
	}

	/// The order of the strips of one variant in the tile list.
	fn strip_order(self) -> u32 {
		match self {
			Side::NorthEast => 0,
			Side::NorthWest => 1,
			Side::SouthEast => 2,
			Side::SouthWest => 3,
		}
	}
}

/// Whether the square at the layered noise value `noise` is a full snow square at the snow target (0 to 100).
pub fn is_full_snow(
	noise: f32,
	target: i32,
) -> bool {
	noise <= target as f32 / 100.0
}

/// The variant of a square's tiles: the same for the same place.
// pzr:dev D786 the variant of a snow tile is picked by the square's place as (x + 3 y) mod 8, where the stock's pick by position is not measured
pub fn variant_at(
	x: i32,
	y: i32,
) -> u32 {
	(x + 3 * y).rem_euclid(FULL_TILES as i32) as u32
}

/// The number of the full tile of a square.
pub fn full_tile(variant: u32) -> u32 {
	FIRST_FULL + variant % FULL_TILES
}

/// The numbers of the edge tiles a square without a full tile is given, from which of its four neighbours carry snow (in the order of
/// [`Side::ALL`]): none for no snow neighbour, one tile for one, three, two adjacent or four; two strips for two opposite neighbours.
pub fn edge_tiles(
	snow_neighbours: [bool; SIDES],
	variant: u32,
) -> Vec<u32> {
	let snowy: Vec<Side> =
		Side::ALL.into_iter().filter(|side| snow_neighbours[side.index()]).collect();
	let v = variant % VARIANTS;
	match snowy.as_slice() {
		[] => Vec::new(),
		[side] => vec![FIRST_STRIP + 4 * v + side.strip_order()],
		[a, b] if are_adjacent(*a, *b) => vec![FIRST_CORNER + 4 * v + corner_order(*a, *b)],
		[a, b] => {
			vec![FIRST_STRIP + 4 * v + a.strip_order(), FIRST_STRIP + 4 * v + b.strip_order()]
		}
		[_, _, _] => {
			let missing = Side::ALL
				.into_iter()
				.find(|side| !snow_neighbours[side.index()])
				.expect("three of four have snow");
			vec![FIRST_COVE + 4 * v + cove_order(missing)]
		}
		_ => vec![variant % 4],
	}
}

fn are_adjacent(
	a: Side,
	b: Side,
) -> bool {
	(a.index() + 1) % SIDES == b.index() || (b.index() + 1) % SIDES == a.index()
}

/// The order of the two-side tiles of one variant: north-east and north-west, south-east and south-west, south-west and north-west,
/// north-east and south-east.
fn corner_order(
	a: Side,
	b: Side,
) -> u32 {
	let has = |side: Side| a == side || b == side;
	match (has(Side::NorthEast), has(Side::SouthEast), has(Side::SouthWest), has(Side::NorthWest)) {
		(true, _, _, true) => 0,
		(_, true, true, _) => 1,
		(_, _, true, true) => 2,
		_ => 3,
	}
}

/// The order of the three-side tiles of one variant by the side that has no snow: south-east, north-east, north-west, south-west.
fn cove_order(missing: Side) -> u32 {
	match missing {
		Side::SouthEast => 0,
		Side::NorthEast => 1,
		Side::NorthWest => 2,
		Side::SouthWest => 3,
	}
}

/// The name of a snow tile.
pub fn tile_name(number: u32) -> String {
	format!("{SNOW_TILE_PREFIX}{number}")
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_target_picks_the_squares_at_or_below_it() {
		assert!(is_full_snow(0.3, 50));
		assert!(!is_full_snow(0.6, 50));
	}

	#[test]
	fn a_lone_snow_neighbour_gives_a_strip_on_its_side() {
		assert_eq!(edge_tiles([true, false, false, false], 0), vec![28]);
		assert_eq!(edge_tiles([false, false, false, true], 1), vec![33]);
	}

	#[test]
	fn two_adjacent_neighbours_give_one_corner_tile() {
		assert_eq!(edge_tiles([true, false, false, true], 0), vec![16]);
		assert_eq!(edge_tiles([false, true, true, false], 0), vec![17]);
		assert_eq!(edge_tiles([false, false, true, true], 2), vec![26]);
		assert_eq!(edge_tiles([true, true, false, false], 0), vec![19]);
	}

	#[test]
	fn two_opposite_neighbours_give_two_strips() {
		assert_eq!(edge_tiles([true, false, true, false], 0), vec![28, 31]);
	}

	#[test]
	fn three_neighbours_give_a_cove_and_four_the_enclosed_tile() {
		assert_eq!(edge_tiles([true, false, true, true], 0), vec![4]);
		assert_eq!(edge_tiles([true, true, true, true], 2), vec![2]);
	}

	#[test]
	fn no_neighbour_gives_no_tile() {
		assert!(edge_tiles([false; 4], 0).is_empty());
		assert_eq!(full_tile(9), 41);
	}
}
