//! Where a texture layer is drawn on the body. spec: render.models.materials.001 MM24, MM25.

use pz_data_appearance::clothing_item::ClothingItemAsset;

use super::body_mask::BodyPartMask;

/// The folder name that says the mask pictures hide nothing.
const NO_MASKS_FOLDER: &str = "none";

/// The parts of the body a texture layer is drawn through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerCoverage {
	/// Wherever the picture has texels: the body visuals, and a layer under a mask folder `none`.
	Everywhere,
	/// Through the mask pictures of the parts that no item worn after the layer hides, from the folder in effect (the default folder when
	/// `None`).
	Through {
		folder: Option<String>,
		visible: BodyPartMask,
	},
}

/// MM24: the coverage of a worn texture-only item, from the garments worn after it in the worn list.
pub fn coverage_after(later: &[&ClothingItemAsset]) -> LayerCoverage {
	let folder = folder_in_effect(later);
	if folder.is_some_and(|folder| folder.eq_ignore_ascii_case(NO_MASKS_FOLDER)) {
		return LayerCoverage::Everywhere;
	}
	let mut visible = BodyPartMask::default();
	for asset in later {
		visible.hide_for_garment(asset);
	}
	LayerCoverage::Through {
		folder: folder.map(str::to_owned),
		visible,
	}
}

/// The mask folder of the last of the later garments that names one.
fn folder_in_effect<'a>(later: &[&'a ClothingItemAsset]) -> Option<&'a str> {
	later
		.iter()
		.rev()
		.filter_map(|asset| asset.masks_folder.as_deref())
		.map(str::trim)
		.find(|folder| !folder.is_empty())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::looks::assembly::body_mask::BodyPart;

	fn garment(
		masks: &[i32],
		folder: Option<&str>,
	) -> ClothingItemAsset {
		let mut asset = ClothingItemAsset::failed("Garment", "g");
		asset.masks = masks.to_vec();
		asset.masks_folder = folder.map(str::to_owned);
		asset
	}

	fn visible(coverage: &LayerCoverage) -> BodyPartMask {
		match coverage {
			LayerCoverage::Through {
				visible,
				..
			} => *visible,
			LayerCoverage::Everywhere => panic!("a layer that is drawn through parts"),
		}
	}

	#[test]
	fn with_nothing_worn_after_it_every_part_is_visible_in_the_default_folder() {
		let coverage = coverage_after(&[]);
		assert_eq!(
			coverage,
			LayerCoverage::Through {
				folder: None,
				visible: BodyPartMask::default()
			}
		);
	}

	#[test]
	fn a_garment_worn_after_it_hides_the_parts_of_its_mask_list() {
		let hood = garment(&[0], None);
		let sleeves = garment(&[3, 5], None);
		assert!(!visible(&coverage_after(&[&hood])).is_visible(BodyPart::Head));
		let arms = visible(&coverage_after(&[&sleeves]));
		assert!(arms.is_visible(BodyPart::Head) && !arms.is_visible(BodyPart::LeftArm));
	}

	#[test]
	fn the_folder_of_a_later_garment_is_in_effect_and_none_draws_everywhere() {
		let jacket = garment(&[1], Some("media/textures/Clothes/Jacket/Masks"));
		let bare = garment(&[], Some(" "));
		let LayerCoverage::Through {
			folder,
			..
		} = coverage_after(&[&jacket, &bare])
		else {
			panic!("through parts");
		};
		assert_eq!(folder.as_deref(), Some("media/textures/Clothes/Jacket/Masks"));
		let nothing = garment(&[0], Some("None"));
		assert_eq!(coverage_after(&[&nothing]), LayerCoverage::Everywhere);
	}
}
