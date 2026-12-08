//! How the character of the creation screens looks: its clothes, hair, beard and skin as the description left them, assembled into the body texture and
//! meshes the renderer draws (spec/sim/player-creation.md PF2, PS8; the pieces are those of [`player_look`](super::player_look)).

use std::path::Path;
use std::sync::Arc;

use pz_actors::looks::assembly::{AssemblyInputs, HairLook, assemble_character, attached_meshes, held_meshes};
use pz_actors::looks::dressing::colour::Tint;
use pz_actors::looks::dressing::locations::BodyLocations;
use pz_actors::looks::dressing::worn::{WornItem, WornItems};
use pz_actors::looks::install_world::AppearanceWorld;
use pz_lua_api::{CharacterDress, LuaHost, WornGarment};
use pz_render_shared::character_model::compose::{ComposerPictures, load_composer_pictures};

use crate::play::held_look::look_mesh_of_held;
use crate::play::player_look::{PlayerLook, look_from_assembly};

/// The texture and the base texture of a garment that names none.
const NO_TEXTURE: i32 = -1;

/// What dressing the played character needs from the install, read once: the Lua-built body locations, the clothing and hair files and the pictures the
/// body texture is composed from. The look is made again each time the character's clothes change.
pub struct CharacterDresser {
	locations: BodyLocations,
	world: AppearanceWorld,
	pictures: ComposerPictures,
}

impl CharacterDresser {
	/// Reads the install's appearance files and the body locations the booted Lua `lua` built.
	pub fn new(
		lua: &LuaHost,
		install: &Path,
	) -> Result<CharacterDresser, String> {
		let locations = lua
			.body_locations()
			.human()
			.ok_or("the shipped Lua defined no Human body location group")?
			.clone();
		Ok(CharacterDresser {
			locations,
			world: AppearanceWorld::load(install)?,
			pictures: load_composer_pictures(install)?,
		})
	}

	/// The look of the character: what it wears, the hair and beard of the description, its skin and body hair.
	pub fn look(
		&mut self,
		dress: &CharacterDress,
	) -> Result<PlayerLook, String> {
		let worn = worn_items(&self.world, &self.locations, &dress.worn);
		let body_visuals = body_visuals(&self.world, &self.locations, &dress.look.body_visuals);
		let look = &dress.look;
		// a woman shows no beard, whatever style her look holds (a description keeps the one it was drawn with while the sex changes)
		let beard = (!dress.female && !look.beard_model.is_empty()).then_some(look.beard_model.as_str());
		let assembly = assemble_character(&AssemblyInputs {
			data: &self.world.data,
			locations: &self.locations,
			female: dress.female,
			skin_index: look.skin_index.clamp(0, i32::from(u8::MAX)) as u8,
			has_body_hair: look.body_hair_index >= 0,
			worn: &worn,
			body_visuals: &body_visuals,
			head: HairLook {
				hair_style: &look.hair_model,
				beard_style: beard,
				hair_colour: tint_of(look.hair_colour),
				beard_colour: tint_of(look.beard_colour),
			},
		});
		let mut made = look_from_assembly(assembly, &mut self.pictures)?;
		let mut held = held_meshes(&self.world.data, &self.world.models, dress.female, &dress.held);
		held.extend(attached_meshes(&self.world.models, dress.female, &dress.attached, &worn, &self.locations));
		if !held.is_empty() {
			// a look made a moment ago has no other holder, so the list can be extended in place
			let look = Arc::make_mut(&mut made.look);
			look.meshes.extend(held.iter().map(look_mesh_of_held));
		}
		Ok(made)
	}
}

fn tint_of([red, green, blue]: [f32; 3]) -> Tint {
	Tint {
		red,
		green,
		blue,
	}
}

/// The garments worn, in the order of the worn list; one whose item the install gives no clothing file or no slot for is left out.
fn worn_items(
	world: &AppearanceWorld,
	locations: &BodyLocations,
	garments: &[WornGarment],
) -> WornItems {
	let mut worn = WornItems::default();
	for garment in garments {
		if let Some(item) = worn_item(world, locations, garment) {
			worn.put_on(item, locations);
		}
	}
	worn
}

fn worn_item(
	world: &AppearanceWorld,
	locations: &BodyLocations,
	garment: &WornGarment,
) -> Option<WornItem> {
	let mut item = blank_item(world, locations, &garment.item_type, &garment.location)?;
	item.tint = tint_of(garment.tint);
	item.base_texture = garment.base_texture;
	item.texture_choice = garment.texture_choice;
	item.decal = garment.decal.clone();
	Some(item)
}

/// The extra body pictures (stubble) the description has on, each at its item's slot.
fn body_visuals(
	world: &AppearanceWorld,
	locations: &BodyLocations,
	item_types: &[String],
) -> Vec<WornItem> {
	item_types
		.iter()
		.filter_map(|item_type| {
			let clothing = world.scripts.clothing_item_of_type(item_type)?;
			let location = &world.scripts.get(clothing)?.location;
			blank_item(world, locations, item_type, location)
		})
		.collect()
}

fn blank_item(
	world: &AppearanceWorld,
	locations: &BodyLocations,
	item_type: &str,
	location: &str,
) -> Option<WornItem> {
	Some(WornItem {
		item_type: item_type.to_owned(),
		location: location.to_owned(),
		location_index: locations.index_of(location)?,
		clothing_item_name: world.scripts.clothing_item_of_type(item_type)?.to_owned(),
		hue: 0.0,
		tint: Tint::WHITE,
		base_texture: NO_TEXTURE,
		texture_choice: NO_TEXTURE,
		decal: None,
	})
}
