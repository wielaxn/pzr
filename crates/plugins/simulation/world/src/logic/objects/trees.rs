//! A tree as the simulation holds it: its size from its sprite, the logs it yields and the health it is made with (spec `sim/weapon-melee.md` WM13).

use crate::view::{SpriteId, WorldView};

/// The sprite property that holds a tree's size.
const SIZE_PROPERTY: &str = "tree";
/// WM13: a tree whose sprite gives no size is of this size.
pub const DEFAULT_TREE_SIZE: u8 = 4;
/// WM13: the sizes there are.
pub const LARGEST_TREE_SIZE: u8 = 8;
/// WM13: the logs a tree of size 1 to 8 yields.
const LOG_YIELD_BY_SIZE: [i32; 8] = [1, 1, 2, 3, 4, 5, 6, 8];
/// WM13: a tree's health grows by this much for each log it yields beyond the first.
const HEALTH_PER_EXTRA_LOG: i32 = 80;
/// WM13: the least health a tree is made with.
const LEAST_TREE_HEALTH: i32 = 40;

/// WM13: the size of a tree of this sprite, 1 to 8; 4 when the sprite's property is missing or is not a whole number.
pub fn tree_size(
	world: &dyn WorldView,
	sprite: SpriteId,
) -> u8 {
	world
		.tiles()
		.sprite(sprite)
		.and_then(|definition| definition.property(SIZE_PROPERTY))
		.and_then(|text| text.trim().parse::<i32>().ok())
		.map_or(DEFAULT_TREE_SIZE, |size| size.clamp(1, i32::from(LARGEST_TREE_SIZE)) as u8)
}

/// WM13: the logs a tree of the size yields.
pub fn log_yield(size: u8) -> i32 {
	LOG_YIELD_BY_SIZE[usize::from(size.clamp(1, LARGEST_TREE_SIZE)) - 1]
}

/// WM13: the health a tree of the size is made with: `max((yield - 1) x 80, 40)`, so 40, 40, 80, 160, 240, 320, 400, 560 for sizes 1 to 8.
pub fn tree_health(size: u8) -> i32 {
	((log_yield(size) - 1) * HEALTH_PER_EXTRA_LOG).max(LEAST_TREE_HEALTH)
}

#[cfg(test)]
mod tests {
	use super::*;

	// WM13: the health of the eight sizes.
	#[test]
	fn the_health_of_the_eight_sizes_is_the_specs() {
		let health: Vec<i32> = (1..=8).map(tree_health).collect();
		assert_eq!(health, [40, 40, 80, 160, 240, 320, 400, 560]);
		assert_eq!((1..=8).map(log_yield).collect::<Vec<_>>(), [1, 1, 2, 3, 4, 5, 6, 8]);
	}
}
