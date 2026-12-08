//! The mesh, or the texture layer, of one worn garment. spec: render.models.assembly.001 MA4, render.models.materials.001 MM4, MM8b.

use pz_data_appearance::clothing_item::ClothingItemAsset;

use super::layer_coverage::LayerCoverage;
use super::mesh_spec::{Attachment, MeshRole, MeshSpec, TextureLayer};
use crate::logic::looks::dressing::worn::WornItem;

/// What a garment adds to the character.
#[derive(Debug, Clone, PartialEq)]
pub enum ClothingPiece {
	Mesh(MeshSpec),
	/// A blank model name: the garment is only a picture on the body (MA4).
	TextureOnly(TextureLayer),
}

/// MA4: the model of the garment for the sex, the alternate one when asked for and the garment has one; names are lower case with forward
/// slashes. `None` for a blank name.
pub fn model_name(
	asset: &ClothingItemAsset,
	female: bool,
	alternate: bool,
) -> Option<String> {
	let own = if female {
		&asset.female_model
	} else {
		&asset.male_model
	};
	let alt = if female {
		&asset.alt_female_model
	} else {
		&asset.alt_male_model
	};
	let chosen = if alternate && alt.as_deref().is_some_and(|name| !name.trim().is_empty()) {
		alt
	} else {
		own
	};
	chosen
		.as_deref()
		.map(str::trim)
		.filter(|name| !name.is_empty())
		.map(|name| name.replace('\\', "/").to_lowercase())
}

/// MA4: the texture a mesh shows: the visual's texture choice, else its base texture, else the first base texture.
pub fn mesh_texture_name(
	asset: &ClothingItemAsset,
	item: &WornItem,
) -> Option<String> {
	picked(&asset.texture_choices, item.texture_choice).or_else(|| layer_texture_name(asset, item))
}

/// MM22: the picture of a garment with no mesh: its base texture the visual picked, else the first one. The texture choices are for meshes.
pub fn layer_texture_name(
	asset: &ClothingItemAsset,
	item: &WornItem,
) -> Option<String> {
	picked(&asset.base_textures, item.base_texture).or_else(|| asset.base_textures.first().cloned())
}

fn picked(
	list: &[String],
	index: i32,
) -> Option<String> {
	usize::try_from(index).ok().and_then(|at| list.get(at)).cloned()
}

/// MA4: the piece a garment adds; a static mesh is carried by the attach bone of the file, the others share the body's skeleton.
pub fn clothing_piece(
	asset: &ClothingItemAsset,
	item: &WornItem,
	female: bool,
	alternate: bool,
	role: MeshRole,
) -> ClothingPiece {
	let Some(model) = model_name(asset, female, alternate) else {
		return ClothingPiece::TextureOnly(TextureLayer {
			texture: layer_texture_name(asset, item),
			tint: item.tint,
			hue: item.hue,
			decal: item.decal.clone(),
			item_name: item.clothing_item_name.clone(),
			location: item.location.clone(),
			coverage: LayerCoverage::Everywhere,
		});
	};
	ClothingPiece::Mesh(MeshSpec {
		role,
		model,
		texture: mesh_texture_name(asset, item),
		tint: item.tint,
		hue: item.hue,
		shader: asset.shader.clone().filter(|name| !name.trim().is_empty()),
		attachment: attachment_of(asset),
		item_name: item.clothing_item_name.clone(),
		coverage: LayerCoverage::Everywhere,
	})
}

/// The attach bone value of a file that names none.
const NO_BONE: &str = "null";

fn attachment_of(asset: &ClothingItemAsset) -> Attachment {
	// pzr:dev D125 an attach bone written as `null` names no bone, so the mesh is a skinned one
	let named = |bone: &&str| !bone.is_empty() && !bone.eq_ignore_ascii_case(NO_BONE);
	match asset.attach_bone.as_deref().map(str::trim).filter(named) {
		Some(bone) => Attachment::Bone(bone.to_owned()),
		None => Attachment::Skinned,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::looks::dressing::colour::Tint;

	fn asset() -> ClothingItemAsset {
		let mut asset = ClothingItemAsset::failed("Cap", "g");
		asset.male_model = Some("Skinned\\Clothes\\Bob_Cap".to_owned());
		asset.female_model = Some("Skinned\\Clothes\\Kate_Cap".to_owned());
		asset.alt_male_model = Some("Skinned\\Clothes\\Bob_Cap_ALT".to_owned());
		asset.texture_choices = vec!["Clothes/Cap1".to_owned(), "Clothes/Cap2".to_owned()];
		asset
	}

	fn item(texture_choice: i32) -> WornItem {
		WornItem {
			item_type: "Base.Cap".to_owned(),
			location: "base:hat".to_owned(),
			location_index: 0,
			clothing_item_name: "Cap".to_owned(),
			hue: 0.0,
			tint: Tint::WHITE,
			base_texture: -1,
			texture_choice,
			decal: None,
		}
	}

	#[test]
	fn the_model_is_the_sexs_lower_cased_and_the_alternate_only_when_the_file_has_one() {
		let asset = asset();
		assert_eq!(model_name(&asset, false, false).as_deref(), Some("skinned/clothes/bob_cap"));
		assert_eq!(model_name(&asset, false, true).as_deref(), Some("skinned/clothes/bob_cap_alt"));
		assert_eq!(model_name(&asset, true, true).as_deref(), Some("skinned/clothes/kate_cap"));
	}

	#[test]
	fn a_mesh_shows_the_visuals_choice_and_a_layer_its_base_texture() {
		let mut asset = asset();
		assert_eq!(mesh_texture_name(&asset, &item(1)).as_deref(), Some("Clothes/Cap2"));
		assert_eq!(mesh_texture_name(&asset, &item(-1)), None);
		asset.base_textures = vec!["Body/Plain".to_owned(), "Body/Other".to_owned()];
		assert_eq!(mesh_texture_name(&asset, &item(1)).as_deref(), Some("Clothes/Cap2"));
		assert_eq!(layer_texture_name(&asset, &item(1)).as_deref(), Some("Body/Plain"));
		let mut picked = item(1);
		picked.base_texture = 1;
		assert_eq!(layer_texture_name(&asset, &picked).as_deref(), Some("Body/Other"));
	}

	#[test]
	fn a_garment_with_both_lists_and_no_model_is_drawn_with_its_base_texture() {
		let mut both = asset();
		both.male_model = Some(String::new());
		both.base_textures = vec!["Body/Plain".to_owned()];
		let ClothingPiece::TextureOnly(layer) =
			clothing_piece(&both, &item(1), false, false, MeshRole::Clothing)
		else {
			panic!("a texture layer");
		};
		assert_eq!(layer.texture.as_deref(), Some("Body/Plain"));
	}

	#[test]
	fn a_blank_model_is_a_texture_layer_and_a_static_model_with_a_bone_is_attached() {
		let mut shirt = asset();
		shirt.male_model = Some(String::new());
		assert!(matches!(
			clothing_piece(&shirt, &item(0), false, false, MeshRole::Clothing),
			ClothingPiece::TextureOnly(_)
		));
		let mut glasses = asset();
		glasses.is_static = true;
		glasses.attach_bone = Some("Bip01_Head".to_owned());
		let ClothingPiece::Mesh(mesh) =
			clothing_piece(&glasses, &item(0), false, false, MeshRole::Clothing)
		else {
			panic!("a mesh");
		};
		assert_eq!(mesh.attachment, Attachment::Bone("Bip01_Head".to_owned()));
		// one stock item writes `null` for the bone it does not have: it is a skinned mesh
		glasses.attach_bone = Some("null".to_owned());
		let ClothingPiece::Mesh(mesh) =
			clothing_piece(&glasses, &item(0), false, false, MeshRole::Clothing)
		else {
			panic!("a mesh");
		};
		assert_eq!(mesh.attachment, Attachment::Skinned);
	}
}
