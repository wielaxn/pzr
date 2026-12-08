//! The meshes of what the hands hold: the model of a held item at the hand's prop bone, or the stand-in clothing item of a bag. spec: held-items HI8
//! to HI10, models-formats MF12.

use pz_data_presentation::model_scripts::{Attachment as ModelAttachment, ModelCatalog, ModelScript};
use pz_items::inventory::Hand;

use super::clothing_mesh::{ClothingPiece, clothing_piece};
use super::mesh_spec::MeshRole;
use crate::logic::held_hands::{AttachedDraw, HeldDraw, HeldShape};
use crate::logic::looks::dressing::colour::Tint;
use crate::logic::looks::dressing::locations::BodyLocations;
use crate::logic::looks::dressing::worn::{WornItem, WornItems};
use pz_data_appearance::data::AppearanceData;

/// The bone that follows the right hand: the primary hand's item hangs on it.
pub const PRIMARY_PROP_BONE: &str = "Bip01_Prop1";
/// The bone that follows the left hand: the secondary hand's item hangs on it.
pub const SECONDARY_PROP_BONE: &str = "Bip01_Prop2";
/// The model scripts of the two bodies; their attachments of the prop bones' names are where a held model's own attachment is put.
const MALE_BODY_MODEL: &str = "MaleBody";
const FEMALE_BODY_MODEL: &str = "FemaleBody";

/// One attachment block of a model script: a point of the model, in the model's own space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttachmentValues {
	pub offset: [f32; 3],
	/// The angles about x, y and z, in degrees.
	pub rotate: [f32; 3],
	pub scale: f32,
}

impl From<&ModelAttachment> for AttachmentValues {
	fn from(attachment: &ModelAttachment) -> AttachmentValues {
		AttachmentValues {
			offset: attachment.offset,
			rotate: attachment.rotate,
			scale: attachment.scale,
		}
	}
}

/// How a held mesh follows the character.
#[derive(Debug, Clone, PartialEq)]
pub enum HeldCarrier {
	/// A skinned stand-in clothing mesh on the body's skeleton.
	Skinned,
	/// A static model on a prop bone, placed by the model script's scale and the attachments of the bone's name (HI10).
	OnBone {
		bone: String,
		model_scale: f32,
		/// The model script's own attachment of the bone's name.
		item_attachment: Option<AttachmentValues>,
		/// The body model script's attachment of the bone's name.
		body_attachment: Option<AttachmentValues>,
	},
}

/// One mesh a hand adds to the character.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldMesh {
	/// The model name, lower case with forward slashes, below `media/models_X`, without an extension.
	pub model: String,
	/// The texture name below `media/textures`; none when the model and the item name none.
	pub texture: Option<String>,
	pub tint: [f32; 3],
	pub carrier: HeldCarrier,
}

/// The prop bone of a hand.
pub fn prop_bone(hand: Hand) -> &'static str {
	match hand {
		Hand::Primary => PRIMARY_PROP_BONE,
		Hand::Secondary => SECONDARY_PROP_BONE,
	}
}

/// The meshes the draws of the hands add; a draw whose model script, clothing file or mesh name the install does not have adds nothing.
pub fn held_meshes(
	data: &AppearanceData,
	models: &ModelCatalog,
	female: bool,
	draws: &[HeldDraw],
) -> Vec<HeldMesh> {
	draws
		.iter()
		.filter_map(|draw| match &draw.shape {
			HeldShape::StaticModel {
				model,
				module,
			} => static_mesh(models, female, draw, model, module),
			HeldShape::StandIn {
				clothing_item,
			} => stand_in_mesh(data, female, draw, clothing_item),
		})
		.collect()
}

fn script_named<'a>(
	models: &'a ModelCatalog,
	module: &str,
	name: &str,
) -> Option<&'a ModelScript> {
	let named = |script: &&ModelScript| script.identity.name.eq_ignore_ascii_case(name);
	let mut candidates = models.models.iter().filter(named);
	let first = candidates.next()?;
	let own_module = |script: &&ModelScript| script.identity.module.eq_ignore_ascii_case(module);
	std::iter::once(first).chain(candidates).find(own_module).or(Some(first))
}

fn attachment_named(
	script: &ModelScript,
	id: &str,
) -> Option<AttachmentValues> {
	script.attachments.iter().find(|a| a.id.eq_ignore_ascii_case(id)).map(AttachmentValues::from)
}

fn static_mesh(
	models: &ModelCatalog,
	female: bool,
	draw: &HeldDraw,
	model: &str,
	module: &str,
) -> Option<HeldMesh> {
	let script = script_named(models, module, model)?;
	let bone = prop_bone(draw.hand);
	let body = script_named(models, "Base", body_model_name(female));
	Some(HeldMesh {
		model: model_path(script)?,
		texture: texture_path(script),
		tint: draw.tint,
		carrier: HeldCarrier::OnBone {
			bone: bone.to_owned(),
			model_scale: script.scale,
			item_attachment: attachment_named(script, bone),
			body_attachment: body.and_then(|body| attachment_named(body, bone)),
		},
	})
}

fn model_path(script: &ModelScript) -> Option<String> {
	Some(script.mesh.as_deref()?.trim().replace('\\', "/").to_lowercase())
}

fn texture_path(script: &ModelScript) -> Option<String> {
	script.texture_name().map(|name| name.trim().replace('\\', "/"))
}

fn body_model_name(female: bool) -> &'static str {
	if female {
		FEMALE_BODY_MODEL
	} else {
		MALE_BODY_MODEL
	}
}

/// The group prefix of the body location an attachment name may stand for.
const LOCATION_PREFIX: &str = "base:";

/// CL10: the slot of an attached item is not drawn while a worn item's location hides it, when the slot's name is a body location of the `Human` group
/// (the shoulder and ankle holsters).
fn is_hidden_by_worn(
	attachment_name: &str,
	worn: &WornItems,
	locations: &BodyLocations,
) -> bool {
	let Some(slot) = locations.index_of(&format!("{LOCATION_PREFIX}{}", attachment_name.to_ascii_lowercase()))
	else {
		return false;
	};
	worn.items.iter().any(|item| locations.hides_model(item.location_index, slot))
}

/// HI13: the meshes of the attached items: each static model on the bone of the body's attachment of its slot's name, placed by that attachment and the
/// inverse of the model's own attachment of the same name, when it has one. A slot whose attachment the body model lacks draws nothing, nor does a slot
/// that a worn item's location hides (CL10).
pub fn attached_meshes(
	models: &ModelCatalog,
	female: bool,
	draws: &[AttachedDraw],
	worn: &WornItems,
	locations: &BodyLocations,
) -> Vec<HeldMesh> {
	let Some(body) = script_named(models, "Base", body_model_name(female)) else {
		return Vec::new();
	};
	draws
		.iter()
		.filter(|draw| !is_hidden_by_worn(&draw.attachment_name, worn, locations))
		.filter_map(|draw| {
			let script = script_named(models, &draw.module, &draw.model)?;
			let on_body = body.attachments.iter().find(|a| a.id.eq_ignore_ascii_case(&draw.attachment_name))?;
			Some(HeldMesh {
				model: model_path(script)?,
				texture: texture_path(script),
				tint: draw.tint,
				carrier: HeldCarrier::OnBone {
					bone: on_body.bone.clone()?,
					model_scale: script.scale,
					item_attachment: attachment_named(script, &draw.attachment_name),
					body_attachment: Some(AttachmentValues::from(on_body)),
				},
			})
		})
		.collect()
}

/// HI9: the stand-in clothing item dressed on the body like a worn garment; its picture is the item's own texture choice, else the first one.
fn stand_in_mesh(
	data: &AppearanceData,
	female: bool,
	draw: &HeldDraw,
	clothing_item: &str,
) -> Option<HeldMesh> {
	let asset = data.asset_of_clothing_item(clothing_item)?;
	let worn = WornItem {
		item_type: String::new(),
		location: String::new(),
		location_index: 0,
		clothing_item_name: clothing_item.to_owned(),
		hue: 0.0,
		tint: Tint {
			red: draw.tint[0],
			green: draw.tint[1],
			blue: draw.tint[2],
		},
		base_texture: -1,
		texture_choice: draw.texture_choice.max(0),
		decal: None,
	};
	let ClothingPiece::Mesh(mesh) = clothing_piece(asset, &worn, female, false, MeshRole::Clothing)
	else {
		return None;
	};
	Some(HeldMesh {
		model: mesh.model,
		texture: mesh.texture,
		tint: draw.tint,
		carrier: HeldCarrier::Skinned,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	fn worn_at(location_index: usize) -> WornItems {
		let mut worn = WornItems::default();
		worn.items.push(WornItem {
			item_type: "Base.Thing".to_owned(),
			location: String::new(),
			location_index,
			clothing_item_name: "Thing".to_owned(),
			hue: 0.0,
			tint: Tint::WHITE,
			base_texture: -1,
			texture_choice: -1,
			decal: None,
		});
		worn
	}

	fn slots() -> BodyLocations {
		let mut locations = BodyLocations::default();
		for id in ["base:jacket", "base:pants", "base:shoulderholster", "base:ankleholster"] {
			locations.add_location(id, false);
		}
		locations.set_hide_model("base:jacket", "base:shoulderholster");
		locations.set_hide_model("base:pants", "base:ankleholster");
		locations
	}

	// ledger: anim.assembly.layers.008
	#[test]
	fn a_jacket_hides_the_shoulder_holster_slot_and_pants_the_ankle_holster_slot() {
		let locations = slots();
		let jacket = worn_at(0);
		let pants = worn_at(1);
		assert!(is_hidden_by_worn("ShoulderHolster", &jacket, &locations));
		assert!(!is_hidden_by_worn("AnkleHolster", &jacket, &locations));
		assert!(is_hidden_by_worn("AnkleHolster", &pants, &locations));
		assert!(!is_hidden_by_worn("ShoulderHolster", &pants, &locations));
	}

	// ledger: anim.assembly.layers.008
	#[test]
	fn a_slot_that_is_no_body_location_is_never_hidden() {
		let locations = slots();
		assert!(!is_hidden_by_worn("holster_right", &worn_at(0), &locations));
		assert!(!is_hidden_by_worn("ShoulderHolster", &WornItems::default(), &locations));
	}
}
