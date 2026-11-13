//! How the character of the creation screens looks: its clothes, hair, beard and skin as the description left them, assembled into the body texture and
//! meshes the renderer draws (spec/sim/player-creation.md PF2, PS8; the pieces are those of [`player_look`](super::player_look)).

use std::path::Path;

use pz_actors::looks::assembly::{AssemblyInputs, HairLook, assemble_character};
use pz_actors::looks::dressing::colour::Tint;
use pz_actors::looks::dressing::locations::BodyLocations;
use pz_actors::looks::dressing::worn::{WornItem, WornItems};
use pz_actors::looks::install_world::AppearanceWorld;
use pz_lua_api::{CharacterDress, LuaHost, WornGarment};

use crate::play::player_look::{PlayerLook, look_of_assembly};

/// The texture and the base texture of a garment that names none.
const NO_TEXTURE: i32 = -1;

/// The look of the character: what it wears, the hair and beard of the description, its skin and body hair.
pub fn build_character_look(
	lua: &LuaHost,
	install: &Path,
	dress: &CharacterDress,
) -> Result<PlayerLook, String> {
	let locations = lua
		.body_locations()
		.human()
		.ok_or("the shipped Lua defined no Human body location group")?
		.clone();
	let world = AppearanceWorld::load(install)?;
	let worn = worn_items(&world, &locations, &dress.worn);
	let body_visuals = body_visuals(&world, &locations, &dress.look.body_visuals);
	let look = &dress.look;
	let beard = (!look.beard_model.is_empty()).then_some(look.beard_model.as_str());
	let assembly = assemble_character(&AssemblyInputs {
		data: &world.data,
		locations: &locations,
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
	look_of_assembly(assembly, install)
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
