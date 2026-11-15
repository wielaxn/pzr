//! The model each item type shows on the floor, from the item scripts and the model scripts.

use std::collections::HashMap;
use std::path::Path;

use pz_content::{LoadedScripts, load_scripts};
use pz_data::script::script_sources;
use pz_data_items::items::ItemScript;
use pz_data_presentation::model_scripts::ModelScript;

use super::{ItemLook, WorldAttachment};

/// The script key that names the model of a weapon (its picture in the hand and on the floor).
const WEAPON_MODEL_KEY: &str = "weaponsprite";
/// The script keys that list the models an item may show, one picked by the item's own number.
const WORLD_MODELS_BY_INDEX_KEY: &str = "worldstaticmodelsbyindex";
const WEAPON_MODELS_BY_INDEX_KEY: &str = "weaponspritesbyindex";
/// The item type of weapons, which lie flat on the floor (`items-g2`: axes and hammers lie on a flat side, a pill bottle stands).
const WEAPON_ITEM_TYPE: &str = "base:weapon";
/// The id of the attachment that says how a model lies on the ground.
const WORLD_ATTACHMENT_ID: &str = "world";
const MODULE_SEPARATOR: char = '.';

/// The look of every item type that has a model, by full type.
#[derive(Debug, Clone, Default)]
pub struct ItemLooks {
	looks: HashMap<String, ItemLook>,
}

impl ItemLooks {
	/// Reads the scripts of an install (no mods) and makes the table. A missing install gives no looks.
	pub fn open(install: &Path) -> ItemLooks {
		match load_scripts(&script_sources(install, &[])) {
			Ok(scripts) => ItemLooks::from_scripts(&scripts),
			Err(_) => ItemLooks::default(),
		}
	}

	/// The table of the scripts a host has read already.
	pub fn from_scripts(scripts: &LoadedScripts) -> ItemLooks {
		let models: HashMap<String, &ModelScript> = scripts
			.models
			.models
			.iter()
			.map(|model| {
				(
					format!("{}{MODULE_SEPARATOR}{}", model.identity.module, model.identity.name),
					model,
				)
			})
			.collect();
		let looks = scripts
			.items
			.catalog
			.all()
			.iter()
			.filter_map(|item| {
				let model_name = model_name_of(item)?;
				let look = look_of(models.get(&model_name)?, item.is_type(WEAPON_ITEM_TYPE))?;
				Some((item.full_type(), look))
			})
			.collect();
		ItemLooks {
			looks,
		}
	}

	/// The look of an item type; `None` when the type has no model on the floor.
	pub fn get(
		&self,
		full_type: &str,
	) -> Option<&ItemLook> {
		self.looks.get(full_type)
	}

	/// How many item types have a look.
	pub fn len(&self) -> usize {
		self.looks.len()
	}

	pub fn is_empty(&self) -> bool {
		self.looks.is_empty()
	}
}

/// The full name of the model an item shows on the floor: the world model, else a weapon's model, else the first of the lists of models by index.
// pzr:dev D572 an item whose script lists models by index (papers, weapons with a forged variant) shows the first of them; the stock shows the one its own number picks
fn model_name_of(item: &ItemScript) -> Option<String> {
	if let Some(name) = item.world_static_model() {
		return Some(name.to_owned());
	}
	let written = item
		.key_text(WEAPON_MODEL_KEY)
		.or_else(|| first_of(item, WORLD_MODELS_BY_INDEX_KEY))
		.or_else(|| first_of(item, WEAPON_MODELS_BY_INDEX_KEY))?
		.trim();
	if written.is_empty() {
		return None;
	}
	Some(if written.contains(MODULE_SEPARATOR) {
		written.to_owned()
	} else {
		format!("{}{MODULE_SEPARATOR}{written}", item.module())
	})
}

fn first_of<'a>(
	item: &'a ItemScript,
	key: &str,
) -> Option<&'a str> {
	item.list_key(key)?.first().map(String::as_str)
}

fn look_of(
	model: &ModelScript,
	is_weapon: bool,
) -> Option<ItemLook> {
	let mesh = model.mesh.clone()?;
	Some(ItemLook {
		mesh: mesh.clone(),
		// pzr:dev D572 a model that names no texture takes the one of its mesh's name (the install holds a texture of that name for each such model)
		texture: model.texture.clone().or_else(|| Some(mesh.clone())),
		scale: model.scale,
		world_attachment: model
			.attachments
			.iter()
			.find(|attachment| attachment.id == WORLD_ATTACHMENT_ID)
			.map(|attachment| WorldAttachment {
				offset: attachment.offset,
				rotate_degrees: attachment.rotate,
			}),
		lies_flat: is_weapon,
	})
}
