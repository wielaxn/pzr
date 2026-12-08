//! Where a garment's picture is drawn: the parts of the body that no garment worn outside it covers, and the folder of mask pictures that cuts it.
//! Serves the texture of a mesh and the picture of a garment without a mesh alike. spec: spec/render/clothing-layers.md CL2 to CL4, CL6
//! (anim.assembly.layers.001 to .004); render.models.materials.001 MM24.

use pz_data_appearance::clothing_item::{ClothingItemAsset, DEFAULT_MASKS_FOLDER};

use super::body_mask::BodyPartMask;

/// The folder name that says a garment's picture is never cut.
const NO_MASKS_FOLDER: &str = "none";
/// The words in a folder name that mark the hats' mask pictures, which cut nothing.
const HAT_MASKS_FOLDER: &str = "clothes/hat/masks";

/// How a garment's picture is cut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerCoverage {
	/// The picture is used as it is: nothing outside it covers a part, or the garment is one that is never cut.
	Everywhere,
	/// The picture is kept through the mask pictures of the parts that no garment worn outside it covers, taken from `folder`.
	Through {
		folder: String,
		visible: BodyPartMask,
	},
}

/// CL3, CL4: how the picture of `item` is cut by the garments worn outside it (`outer`, the nearest first).
pub fn coverage_of(
	item: &ClothingItemAsset,
	outer: &[&ClothingItemAsset],
) -> LayerCoverage {
	let visible = parts_left_by(outer);
	if visible == BodyPartMask::default() {
		return LayerCoverage::Everywhere;
	}
	match cut_folder(item, outer) {
		Some(folder) => LayerCoverage::Through {
			folder,
			visible,
		},
		None => LayerCoverage::Everywhere,
	}
}

/// CL2: the parts of the body that none of the garments covers; a garment's cover list counts whatever its own folder says.
pub fn parts_left_by(garments: &[&ClothingItemAsset]) -> BodyPartMask {
	let mut visible = BodyPartMask::default();
	for garment in garments {
		visible.hide_for_garment(garment);
	}
	visible
}

/// CL6: the folder whose mask pictures cut the body's skin: the underlay folder of the innermost garment that lists parts and names one that is not the
/// default; the default folder when none does. `garments` run from the innermost out.
pub fn skin_masks_folder(garments: &[&ClothingItemAsset]) -> String {
	garments
		.iter()
		.filter(|garment| !garment.masks.is_empty())
		.find_map(|garment| named_underlay_folder(garment))
		.unwrap_or_else(|| DEFAULT_MASKS_FOLDER.to_owned())
}

/// CL4: the folder that cuts the picture of `item`; `None` when the item is never cut (its own folder is `none` or a hat's).
fn cut_folder(
	item: &ClothingItemAsset,
	outer: &[&ClothingItemAsset],
) -> Option<String> {
	let own = item.masks_folder.as_deref().map(normalized).unwrap_or_default();
	if own == NO_MASKS_FOLDER || own.contains(HAT_MASKS_FOLDER) {
		return None;
	}
	if !is_default_folder(&own) {
		return item.masks_folder.as_deref().map(|folder| folder.trim().to_owned());
	}
	let under = outer.iter().find_map(|garment| named_underlay_folder(garment));
	Some(under.unwrap_or_else(|| DEFAULT_MASKS_FOLDER.to_owned()))
}

/// The underlay folder of a garment when it names one that is not the default.
fn named_underlay_folder(garment: &ClothingItemAsset) -> Option<String> {
	let folder = garment.underlay_masks_folder.as_deref()?.trim();
	(!is_default_folder(&normalized(folder))).then(|| folder.to_owned())
}

fn is_default_folder(normalized_folder: &str) -> bool {
	normalized_folder.is_empty() || normalized_folder == normalized(DEFAULT_MASKS_FOLDER)
}

/// A folder name as compared: lower case, forward slashes, no blanks around it.
fn normalized(folder: &str) -> String {
	folder.trim().replace('\\', "/").to_lowercase()
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::looks::assembly::body_mask::BodyPart;

	const JACKET_OWN: &str = "media/textures/Clothes/Jacket/Masks_Leather";
	const JACKET_UNDER: &str = "media/textures/Clothes/Jacket/Masks";
	const VEST_UNDER: &str = "media/textures/Clothes/Vest/Masks";

	fn garment(
		masks: &[i32],
		folder: Option<&str>,
		underlay: Option<&str>,
	) -> ClothingItemAsset {
		let mut asset = ClothingItemAsset::failed("Garment", "g");
		asset.masks = masks.to_vec();
		asset.masks_folder = Some(folder.unwrap_or(DEFAULT_MASKS_FOLDER).to_owned());
		asset.underlay_masks_folder = Some(underlay.unwrap_or(DEFAULT_MASKS_FOLDER).to_owned());
		asset
	}

	fn leather_jacket() -> ClothingItemAsset {
		garment(&[12, 13, 14, 3, 5], Some(JACKET_OWN), Some(JACKET_UNDER))
	}

	fn plain_shirt() -> ClothingItemAsset {
		garment(&[], None, None)
	}

	fn cut(coverage: LayerCoverage) -> (String, BodyPartMask) {
		match coverage {
			LayerCoverage::Through {
				folder,
				visible,
			} => (folder, visible),
			LayerCoverage::Everywhere => panic!("a picture that is cut"),
		}
	}

	// ledger: anim.assembly.layers.001
	#[test]
	fn with_nothing_worn_outside_it_the_picture_is_used_as_it_is() {
		assert_eq!(coverage_of(&plain_shirt(), &[]), LayerCoverage::Everywhere);
		let ring = garment(&[], Some("none"), None);
		assert_eq!(coverage_of(&plain_shirt(), &[&ring]), LayerCoverage::Everywhere);
	}

	// ledger: anim.assembly.layers.001
	#[test]
	fn the_parts_of_the_outer_cover_lists_are_left_out_of_the_visible_set() {
		let jacket = leather_jacket();
		let (_, visible) = cut(coverage_of(&plain_shirt(), &[&jacket]));
		assert!(!visible.is_visible(BodyPart::Chest) && !visible.is_visible(BodyPart::LeftArm));
		assert!(visible.is_visible(BodyPart::Head) && visible.is_visible(BodyPart::LeftLeg));
	}

	// ledger: anim.assembly.layers.002
	#[test]
	fn an_item_with_the_default_folder_takes_the_underlay_folder_of_the_nearest_outer_item_that_names_one() {
		let jacket = leather_jacket();
		let vest = garment(&[12], None, Some(VEST_UNDER));
		let (folder, _) = cut(coverage_of(&plain_shirt(), &[&jacket, &vest]));
		assert_eq!(folder, JACKET_UNDER, "not the jacket's own folder, not the vest's");
		let (folder, _) = cut(coverage_of(&plain_shirt(), &[&vest, &jacket]));
		assert_eq!(folder, VEST_UNDER);
	}

	// ledger: anim.assembly.layers.002
	#[test]
	fn with_no_outer_underlay_folder_the_default_folder_cuts() {
		let sleeves = garment(&[3, 5], None, None);
		let (folder, _) = cut(coverage_of(&plain_shirt(), &[&sleeves]));
		assert_eq!(folder, DEFAULT_MASKS_FOLDER);
	}

	// ledger: anim.assembly.layers.002
	#[test]
	fn an_item_with_a_folder_of_its_own_keeps_it() {
		let jacket = leather_jacket();
		let own = "media/textures/Clothes/Jumper/Masks";
		let (folder, _) = cut(coverage_of(&garment(&[12], Some(own), None), &[&jacket]));
		assert_eq!(folder, own);
	}

	// ledger: anim.assembly.layers.002
	#[test]
	fn a_cap_and_an_item_with_the_folder_none_are_never_cut() {
		let jacket = leather_jacket();
		let cap = garment(&[], Some("media/textures/Clothes/Hat/Masks"), None);
		let glasses = garment(&[], Some("None"), None);
		assert_eq!(coverage_of(&cap, &[&jacket]), LayerCoverage::Everywhere);
		assert_eq!(coverage_of(&glasses, &[&jacket]), LayerCoverage::Everywhere);
	}

	// ledger: anim.assembly.layers.003
	#[test]
	fn the_cover_list_of_an_item_with_the_folder_none_still_covers() {
		let gloves = garment(&[4, 6], Some("none"), None);
		let (_, visible) = cut(coverage_of(&plain_shirt(), &[&gloves]));
		assert!(!visible.is_visible(BodyPart::LeftHand) && !visible.is_visible(BodyPart::RightHand));
	}

	// ledger: anim.assembly.layers.004
	#[test]
	fn the_skin_takes_the_underlay_folder_of_the_innermost_item_that_lists_parts_and_names_one() {
		let jacket = leather_jacket();
		let vest = garment(&[12], None, Some(VEST_UNDER));
		let glasses = garment(&[], None, Some("media/textures/Clothes/Glasses/Masks"));
		assert_eq!(skin_masks_folder(&[&glasses, &vest, &jacket]), VEST_UNDER);
		assert_eq!(skin_masks_folder(&[&glasses]), DEFAULT_MASKS_FOLDER);
		assert_eq!(skin_masks_folder(&[]), DEFAULT_MASKS_FOLDER);
	}
}
