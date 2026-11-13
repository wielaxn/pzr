//! Which tiles are roof pieces (spec `spec/render/cutaway.md` C31): a sloped piece stands over a room with nothing under it, a flat
//! piece is a floor of its own, and each carries a roof group that names the floor the room gets.

use std::ops::RangeInclusive;

use pz_data_tiles::{Sprite, object_type_index};

use super::ground::Ground;
use crate::view::{SpriteId, SquarePos};

/// The object types of the three roof pieces.
const ROOF_TYPES: [&str; 3] = ["WestRoofT", "WestRoofB", "WestRoofM"];
/// The tile flags that make a floor sit a third or two thirds of a square up (a sloped surface).
const HEIGHT_FLAGS: [&str; 2] = ["FloorHeightOneThird", "FloorHeightTwoThirds"];
const SOLID_FLOOR_FLAG: &str = "solidfloor";
/// The tile property that names the group of a roof tile.
const ROOF_GROUP_PROPERTY: &str = "RoofGroup";
/// The groups a roof tile can have; a missing or other value counts as no group.
const ROOF_GROUPS: RangeInclusive<u32> = 1..=10;
/// The group of a roof tile that has none.
pub(super) const NO_GROUP: u32 = 0;

pub(super) fn is_roof_piece(tile: &Sprite) -> bool {
	tile.object_type
		.is_some_and(|kind| ROOF_TYPES.iter().any(|name| object_type_index(name) == Some(kind)))
}

fn has_height(tile: &Sprite) -> bool {
	HEIGHT_FLAGS.iter().any(|flag| tile.has_flag(flag))
}

/// C31: a roof piece without a solid floor, or with a height flag.
fn is_sloped_roof(tile: &Sprite) -> bool {
	is_roof_piece(tile) && (!tile.has_flag(SOLID_FLOOR_FLAG) || has_height(tile))
}

/// C31: a roof piece with a solid floor and no height flag.
fn is_flat_roof(tile: &Sprite) -> bool {
	is_roof_piece(tile) && tile.has_flag(SOLID_FLOOR_FLAG) && !has_height(tile)
}

/// A roof piece that is a floor with a height: a floor that does not let the scan go on (C31 b).
pub(super) fn is_roof_piece_with_height(tile: &Sprite) -> bool {
	is_roof_piece(tile) && has_height(tile)
}

/// C31 c: the roof group of a tile; none, or a number outside 1 to 10, is 0.
pub(super) fn roof_group(tile: &Sprite) -> u32 {
	tile.property(ROOF_GROUP_PROPERTY)
		.and_then(|text| text.trim().parse::<u32>().ok())
		.filter(|group| ROOF_GROUPS.contains(group))
		.unwrap_or(NO_GROUP)
}

impl Ground<'_> {
	/// The first sloped roof piece on the square.
	fn sloped_roof_on(
		&self,
		at: SquarePos,
	) -> Option<SpriteId> {
		self.sprites(at)
			.into_iter()
			.find(|&sprite| self.definition(sprite).is_some_and(is_sloped_roof))
	}

	/// The first flat roof piece on the square.
	fn flat_roof_on(
		&self,
		at: SquarePos,
	) -> Option<SpriteId> {
		self.sprites(at)
			.into_iter()
			.find(|&sprite| self.definition(sprite).is_some_and(is_flat_roof))
	}

	/// C31 b: a sloped piece on the square, else a flat piece on the square above it.
	pub(super) fn roof_tile_at(
		&self,
		at: SquarePos,
	) -> Option<SpriteId> {
		self.sloped_roof_on(at).or_else(|| self.flat_roof_on(SquarePos::new(at.x, at.y, at.z + 1)))
	}

	/// C31 b: the first roof tile on the 48 other squares within `reach` of the square, x from west to east and y from north to south.
	pub(super) fn roof_tile_near(
		&self,
		at: SquarePos,
		reach: i32,
	) -> Option<SpriteId> {
		(-reach..=reach)
			.flat_map(|dx| (-reach..=reach).map(move |dy| (dx, dy)))
			.filter(|&offset| offset != (0, 0))
			.find_map(|(dx, dy)| self.roof_tile_at(SquarePos::new(at.x + dx, at.y + dy, at.z)))
	}
}
