//! Which objects are trees: the tile of the object's picture has the object type `tree` (spec projection.md S2, tile-definitions.md P6).

pub mod depth;
pub mod env;
pub mod fade;
pub mod mask;

use pz_data_tiles::{Sprite, object_type_index};

/// The object type of a tree's tile.
const TREE_TYPE: &str = "tree";

/// Whether a tile's definition makes the object that shows it a tree. The erosion trees (`e_<kind>_1_N`) and the jumbo trees
/// (`e_<kind>JUMBO_1_N`, `JUMBOXL`, `JUMBOXXL`) have it; a sprite the scene adds as a plain object has it too, which is why the
/// caller asks only for objects the world holds (the map's and erosion's), never for the scene's.
pub fn is_tree_sprite(sprite: &Sprite) -> bool {
	object_type_index(TREE_TYPE).is_some() && sprite.object_type == object_type_index(TREE_TYPE)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sprite_of_type(name: &str) -> Sprite {
		let mut sprite = Sprite::for_tile("e_redmaple_1_2", 1);
		sprite.object_type = object_type_index(name);
		sprite
	}

	#[test]
	fn a_tile_of_the_tree_type_is_a_tree_and_the_other_types_are_not() {
		assert!(is_tree_sprite(&sprite_of_type("tree")));
		assert!(!is_tree_sprite(&sprite_of_type("doorW")));
		assert!(!is_tree_sprite(&Sprite::for_tile("blood_floor_large_01_0", 2)));
	}
}
