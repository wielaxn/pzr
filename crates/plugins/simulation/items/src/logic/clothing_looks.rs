//! What a piece of clothing's file says about the look a new item of it starts with: whether it takes a random tint, and how many base textures and
//! texture choices it lists (spec: data/clothing-outfits.md O5, O10; sim/inventory-engine.md CR7).

use std::collections::HashMap;

use pz_data_appearance::AppearanceData;

/// The look-relevant part of one clothing file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClothingLook {
	pub allow_random_tint: bool,
	pub base_texture_count: usize,
	pub texture_choice_count: usize,
	/// The texture names the file lists, in file order.
	pub base_textures: Vec<String>,
	pub texture_choices: Vec<String>,
	/// Whether the file names a model for both sexes (a garment with no model is a picture on the body).
	pub has_model: bool,
	/// Whether the file names a bone the garment's model is carried by.
	pub has_attach_bone: bool,
}

/// The looks of every clothing file, by the name the item scripts give (`ClothingItem = Tshirt_DefaultTEXTURE_TINT`).
#[derive(Debug, Clone, Default)]
pub struct ClothingLooks {
	by_name: HashMap<String, ClothingLook>,
}

impl ClothingLooks {
	/// The looks of the clothing files an appearance read found.
	pub fn from_appearance(data: &AppearanceData) -> ClothingLooks {
		let by_name = data
			.assets()
			.map(|asset| {
				let look = ClothingLook {
					allow_random_tint: asset.allow_random_tint,
					base_texture_count: asset.base_textures.len(),
					texture_choice_count: asset.texture_choices.len(),
					base_textures: asset.base_textures.clone(),
					texture_choices: asset.texture_choices.clone(),
					has_model: asset.has_model(),
					has_attach_bone: asset.attach_bone.as_deref().is_some_and(|bone| !bone.is_empty()),
				};
				(asset.name.clone(), look)
			})
			.collect();
		ClothingLooks {
			by_name,
		}
	}

	/// The look of the clothing file with this name.
	pub fn get(
		&self,
		clothing_item: &str,
	) -> Option<ClothingLook> {
		self.by_name.get(clothing_item).cloned()
	}
}
