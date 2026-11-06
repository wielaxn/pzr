//! Whether a square of level 0 is outdoors and open to the sky, the flag erosion needs (spec `spec/data/erosion.md`
//! R11): the square is in no room and no square above it in its column has a floor or roof.
//!
//! Like `erosion.rs`, this is a copy of what `pz-render-shared` still has until step W3.

use std::collections::HashSet;

use crate::objects::{CreatedChunk, TileSprites};
use pz_data_maps::MetaGrid;
use pz_data_tiles::flag_index;

/// The tile flag of a solid floor, which is also what a roof is made of (rain does not pass it).
const SOLID_FLOOR_FLAG: &str = "solidfloor";
const FIRST_LEVEL_ABOVE_GROUND: i32 = 1;

/// The squares of a chunk, as places inside it, that have a floor or roof somewhere above ground level.
pub(crate) fn columns_under_a_floor(
	sprites: &TileSprites,
	chunk: &CreatedChunk,
) -> HashSet<(u8, u8)> {
	let Some(floor_flag) = flag_index(SOLID_FLOOR_FLAG) else {
		return HashSet::new();
	};
	chunk
		.squares
		.range((FIRST_LEVEL_ABOVE_GROUND, 0, 0)..)
		.filter(|(_, square)| {
			square.objects.iter().any(|object| {
				sprites
					.sprite(object.visible_sprite())
					.flags
					.contains(&floor_flag)
			})
		})
		.map(|(&(_, x, y), _)| (x, y))
		.collect()
}

/// R11: outdoors and open to the sky: in no room, and not under a floor or roof of the columns found above.
pub(crate) fn is_exterior(
	grid: &MetaGrid,
	under_a_floor: &HashSet<(u8, u8)>,
	(x, y): (i32, i32),
	place: (u8, u8),
) -> bool {
	grid.room_at(x, y, 0).is_none() && !under_a_floor.contains(&place)
}
