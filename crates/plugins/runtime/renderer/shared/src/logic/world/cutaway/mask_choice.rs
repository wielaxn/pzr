//! Which block of the mask picture cuts a wall piece (spec `spec/render/cutaway.md` C9).

use super::CutFlags;
use super::squares::SquareMap;
use crate::sprites::MaskBlock;

/// Bit 1: north wall cut; bit 2: west wall cut.
const NORTH_CUT: u8 = 1;
const WEST_CUT: u8 = 2;

/// What the choice looks at.
pub struct Neighbourhood<'a> {
	pub map: &'a SquareMap,
	pub flags: &'a CutFlags,
	pub level: i32,
}

impl Neighbourhood<'_> {
	fn lacks_bit(
		&self,
		(x, y): (i32, i32),
		bit: u8,
	) -> bool {
		self.flags.of(x, y, self.level) & bit == 0
	}

	/// A square with a wall-like north wall that has no corner post (cutaway.md C9).
	fn cut_capable_north(
		&self,
		(x, y): (i32, i32),
	) -> bool {
		self.map
			.get(x, y, self.level)
			.is_some_and(|s| s.walls.north_wall_like && !s.walls.corner_post)
	}

	fn cut_capable_west(
		&self,
		(x, y): (i32, i32),
	) -> bool {
		self.map
			.get(x, y, self.level)
			.is_some_and(|s| s.walls.west_wall_like && !s.walls.corner_post)
	}

	/// The north neighbour has no west cut but could have one.
	fn north_neighbour_ends_a_west_wall(
		&self,
		(x, y): (i32, i32),
	) -> bool {
		self.lacks_bit((x, y - 1), WEST_CUT) && self.cut_capable_west((x, y - 1))
	}

	/// The west neighbour has no north cut but could have one.
	fn west_neighbour_ends_a_north_wall(
		&self,
		(x, y): (i32, i32),
	) -> bool {
		self.lacks_bit((x - 1, y), NORTH_CUT) && self.cut_capable_north((x - 1, y))
	}
}

/// C9: the block for a north piece on a square with its north wall cut: the band; with a post at the right end where the east
/// neighbour's north wall is not cut; then with a post at the left end where the west or north neighbour's wall is not cut. The last
/// rule that applies wins.
pub fn north_block(
	near: &Neighbourhood<'_>,
	at: (i32, i32),
) -> MaskBlock {
	let mut block = MaskBlock::NorthBand;
	if near.lacks_bit((at.0 + 1, at.1), NORTH_CUT) && near.cut_capable_north((at.0 + 1, at.1)) {
		block = MaskBlock::NorthBandAndRightPost;
	}
	if near.west_neighbour_ends_a_north_wall(at) || near.north_neighbour_ends_a_west_wall(at) {
		block = MaskBlock::NorthBandAndLeftPost;
	}
	block
}

/// C9: the block for a west piece on a square with its west wall cut; the first rule that applies wins.
pub fn west_block(
	near: &Neighbourhood<'_>,
	at: (i32, i32),
) -> MaskBlock {
	let south = (at.0, at.1 + 1);
	let south_is_cut = !near.lacks_bit(south, WEST_CUT);
	if near.north_neighbour_ends_a_west_wall(at) {
		return MaskBlock::WestBandAndLeftPost;
	}
	if south_is_cut {
		if near.west_neighbour_ends_a_north_wall(at)
			|| (near.lacks_bit(at, NORTH_CUT) && near.cut_capable_north(at))
		{
			return MaskBlock::WestBandAndLeftPost;
		}
		return MaskBlock::WestBand;
	}
	if near.cut_capable_west(south) {
		return MaskBlock::WestBandAndRightPost;
	}
	if near.west_neighbour_ends_a_north_wall(at) {
		return MaskBlock::WestBandAndLeftPost;
	}
	MaskBlock::WestBand
}

/// C9: the corner post is a short end where the west neighbour's north wall or the north neighbour's west wall stops, else whole.
pub fn post_block(
	near: &Neighbourhood<'_>,
	at: (i32, i32),
) -> MaskBlock {
	if near.west_neighbour_ends_a_north_wall(at) || near.north_neighbour_ends_a_west_wall(at) {
		MaskBlock::PostWhole
	} else {
		MaskBlock::PostStub
	}
}
