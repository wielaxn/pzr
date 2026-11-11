//! The meshes of a character in drawing order. spec: render.models.assembly.001 MA3 to MA8.

use std::collections::VecDeque;

use pz_data_appearance::clothing_item::ClothingItemAsset;
use pz_data_appearance::data::AppearanceData;

use super::body_mask::{BodyPart, BodyPartMask};
use super::clothing_mesh::{ClothingPiece, clothing_piece};
use super::head_meshes::{beard_mesh, hair_mesh, hat_category, hides_beard};
use super::item_visibility::{is_hidden, uses_alt_model};
use super::layer_coverage::coverage_after;
use super::mesh_spec::{MeshRole, MeshSpec, TextureLayer};
use super::skin::{BodyMesh, skin_texture_name};
use crate::logic::looks::dressing::colour::Tint;
use crate::logic::looks::dressing::locations::BodyLocations;
use crate::logic::looks::dressing::worn::{WornItem, WornItems};

/// The head of a character as its visual keeps it.
#[derive(Debug, Clone)]
pub struct HairLook<'a> {
	pub hair_style: &'a str,
	pub beard_style: Option<&'a str>,
	pub hair_colour: Tint,
	pub beard_colour: Tint,
}

/// What the assembly reads.
pub struct AssemblyInputs<'a> {
	pub data: &'a AppearanceData,
	/// The body-location group `Human` the game's Lua built.
	pub locations: &'a BodyLocations,
	pub female: bool,
	pub skin_index: u8,
	pub has_body_hair: bool,
	pub worn: &'a WornItems,
	/// The wounds, bandages and similar items of the character's own body visual (MA6), in the order they were added.
	pub body_visuals: &'a [WornItem],
	pub head: HairLook<'a>,
}

/// What the character is drawn with.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterAssembly {
	pub body: BodyMesh,
	/// The skin file below `media/textures/Body`, without extension (MM1).
	pub skin_texture: String,
	/// The meshes in drawing order: body visuals (last added first), clothes (first worn first), beard, hair (MA8). The body is not in the list.
	pub meshes: Vec<MeshSpec>,
	/// The body visuals and clothes that have no mesh, in the order they are put on the body's texture: body visuals first, then the worn items in
	/// worn order (MM25).
	pub texture_layers: Vec<TextureLayer>,
	/// The parts of the body the visible clothes leave uncovered (MM5).
	pub visible_parts: BodyPartMask,
	/// The names of the worn items another item's location hides (MA3).
	pub hidden_items: Vec<String>,
}

/// A worn garment with its clothing item file.
struct Garment<'a> {
	item: &'a WornItem,
	asset: &'a ClothingItemAsset,
}

/// MA3 to MA8: the body, the meshes of the visible garments, the hair and the beard.
pub fn assemble_character(inputs: &AssemblyInputs<'_>) -> CharacterAssembly {
	let worn = &inputs.worn.items;
	let (shown, hidden_items) = split_hidden(inputs, worn);
	let assets: Vec<&ClothingItemAsset> = shown.iter().map(|garment| garment.asset).collect();
	let visible_parts = visible_parts(&assets);
	let mut list: VecDeque<MeshSpec> = VecDeque::new();
	if visible_parts.is_visible(BodyPart::Head) {
		push_head(inputs, &assets, &mut list);
	}
	let mut worn_layers = Vec::new();
	for (at, garment) in shown.iter().enumerate().rev() {
		let alternate = uses_alt_model(garment.item, worn, inputs.locations);
		match clothing_piece(
			garment.asset,
			garment.item,
			inputs.female,
			alternate,
			MeshRole::Clothing,
		) {
			ClothingPiece::Mesh(mesh) => list.push_front(mesh),
			ClothingPiece::TextureOnly(mut layer) => {
				layer.coverage = coverage_after(&assets[at + 1..]);
				worn_layers.insert(0, layer);
			}
		}
	}
	let mut texture_layers = Vec::new();
	push_body_visuals(inputs, &mut list, &mut texture_layers);
	texture_layers.extend(worn_layers);
	CharacterAssembly {
		body: BodyMesh::of_sex(inputs.female),
		skin_texture: skin_texture_name(inputs.female, inputs.skin_index, inputs.has_body_hair),
		meshes: list.into(),
		texture_layers,
		visible_parts,
		hidden_items,
	}
}

/// MA6: the body visuals, each put at the front of the mesh list when it has a mesh, else on the list of layers in the order they were added.
fn push_body_visuals(
	inputs: &AssemblyInputs<'_>,
	list: &mut VecDeque<MeshSpec>,
	layers: &mut Vec<TextureLayer>,
) {
	for visual in inputs.body_visuals {
		let Some(asset) = inputs.data.asset_of_clothing_item(&visual.clothing_item_name) else {
			continue;
		};
		match clothing_piece(asset, visual, inputs.female, false, MeshRole::BodyVisual) {
			ClothingPiece::Mesh(mesh) => list.push_front(mesh),
			ClothingPiece::TextureOnly(layer) => layers.push(layer),
		}
	}
}

/// MA3, MA5: the worn garments that no other item hides and whose file is ready, and the names of the hidden ones.
fn split_hidden<'a>(
	inputs: &'a AssemblyInputs<'a>,
	worn: &'a [WornItem],
) -> (Vec<Garment<'a>>, Vec<String>) {
	let mut shown = Vec::new();
	let mut hidden = Vec::new();
	for item in worn {
		if is_hidden(item, worn, inputs.locations) {
			hidden.push(item.clothing_item_name.clone());
			continue;
		}
		if let Some(asset) =
			inputs.data.asset_of_clothing_item(&item.clothing_item_name).filter(|a| a.is_ready())
		{
			shown.push(Garment {
				item,
				asset,
			});
		}
	}
	(shown, hidden)
}

/// MM5: the parts the shown garments' masks leave uncovered.
fn visible_parts(assets: &[&ClothingItemAsset]) -> BodyPartMask {
	let mut mask = BodyPartMask::default();
	for asset in assets {
		mask.hide_for_garment(asset);
	}
	mask
}

/// MA7: the hair, then the beard, each put at the front of the list.
fn push_head(
	inputs: &AssemblyInputs<'_>,
	assets: &[&ClothingItemAsset],
	list: &mut VecDeque<MeshSpec>,
) {
	let head = &inputs.head;
	let hat = hat_category(assets);
	let hair = hair_mesh(&inputs.data.hair, inputs.female, head.hair_style, hat, head.hair_colour);
	list.extend(hair);
	let beard = beard_mesh(
		&inputs.data.beards,
		inputs.female,
		head.beard_style,
		hides_beard(assets),
		head.beard_colour,
	);
	if let Some(beard) = beard {
		list.push_front(beard);
	}
}
