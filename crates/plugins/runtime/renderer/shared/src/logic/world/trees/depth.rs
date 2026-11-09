//! Which sprites are trees: the pictures of the erosion trees, whose pixels all share one depth (spec draw-order.md O4c).

use pz_world::tree_picture_prefixes;

/// The pictures `e_<kind>_1_N` of the ordinary trees. The jumbo pictures (`e_<kind>JUMBO_1_N`) are not trees in this sense: their rule
/// is not measured (O4c, "Open").
pub struct TreeSprites {
	prefixes: Vec<String>,
}

impl TreeSprites {
	/// The tree kinds of `spec/data/erosion-kinds.tsv`.
	pub fn stock() -> TreeSprites {
		let prefixes = tree_picture_prefixes();
		TreeSprites {
			prefixes,
		}
	}

	/// Whether a sprite name is a picture of an ordinary tree (the base picture or a seasonal one attached to it).
	pub fn is_tree(
		&self,
		sprite_name: &str,
	) -> bool {
		self.prefixes.iter().any(|prefix| {
			sprite_name.strip_prefix(prefix.as_str()).is_some_and(|number| {
				!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
			})
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn ordinary_tree_pictures_are_trees_and_jumbo_pictures_and_other_plants_are_not() {
		let trees = TreeSprites::stock();
		assert!(trees.is_tree("e_americanholly_1_2"));
		assert!(trees.is_tree("e_dogwood_1_14"));
		assert!(!trees.is_tree("e_dogwoodJUMBO_1_1"));
		assert!(!trees.is_tree("e_newgrass_1_5"));
		assert!(!trees.is_tree("f_bushes_1_3"));
		assert!(!trees.is_tree("e_dogwood_1_"));
	}
}
