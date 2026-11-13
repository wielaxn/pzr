//! C31 c: the sprite of a roof floor, by the roof group of the tile that made the square qualify.

use std::collections::HashMap;

use super::ground::Ground;
use super::roof_tiles::{NO_GROUP, is_roof_piece, roof_group};
use crate::view::SpriteId;

/// The floor of a square whose roof tile has no group.
const UNGROUPED_FLOOR: &str = "carpentry_02_57";
/// Roof group 4 names the invisible floor; the tile data's flat tile of that group is another picture (spec table, source only).
const INVISIBLE_GROUP: u32 = 4;
const INVISIBLE_FLOOR: &str = "invisible_01_0";
const SOLID_FLOOR_FLAG: &str = "solidfloor";

/// The floor sprite of each roof group the install's tile data names: for the groups 1 to 10 but 4, the first flat floor tile that carries
/// the group and is not itself a roof piece.
pub(super) struct FloorSprites {
	by_group: HashMap<u32, SpriteId>,
}

impl FloorSprites {
	pub(super) fn read(ground: &Ground<'_>) -> FloorSprites {
		let tiles = ground.tiles();
		let mut by_group = HashMap::new();
		let named = |name: &str, group: u32, by_group: &mut HashMap<u32, SpriteId>| {
			if let Some(id) = tiles.id(name) {
				by_group.insert(group, id);
			}
		};
		named(UNGROUPED_FLOOR, NO_GROUP, &mut by_group);
		named(INVISIBLE_FLOOR, INVISIBLE_GROUP, &mut by_group);
		for key in 0..tiles.table().len() as u32 {
			let id = SpriteId(key);
			let Some(tile) = tiles.sprite(id) else {
				continue;
			};
			let group = roof_group(tile);
			if group != NO_GROUP
				&& group != INVISIBLE_GROUP
				&& tile.has_flag(SOLID_FLOOR_FLAG)
				&& !is_roof_piece(tile)
			{
				by_group.entry(group).or_insert(id);
			}
		}
		FloorSprites {
			by_group,
		}
	}

	/// The floor of a roof group.
	pub(super) fn of_group(
		&self,
		group: u32,
	) -> Option<SpriteId> {
		self.by_group.get(&group).copied()
	}

	/// The floor for the roof tile that qualified a square.
	pub(super) fn for_roof_tile(
		&self,
		ground: &Ground<'_>,
		roof_tile: SpriteId,
	) -> Option<SpriteId> {
		self.of_group(ground.definition(roof_tile).map_or(NO_GROUP, roof_group))
	}
}
