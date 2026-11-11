//! What the make-up tests share: the install, and the assembly of a bald woman wearing items by their full types.
#![allow(dead_code)] // each test file uses some of the helpers

use std::path::{Path, PathBuf};

use pz_actors::looks::assembly::{AssemblyInputs, CharacterAssembly, HairLook, assemble_character};
use pz_actors::looks::dressing::colour::Tint;
use pz_actors::looks::dressing::locations::BodyLocations;
use pz_actors::looks::dressing::worn::{WornItem, WornItems};
use pz_actors::looks::dressing::{DressSettings, Dresser};
use pz_actors::looks::install_world::AppearanceWorld;
use pz_core::rng::WorldRng;
use pz_lua_api::LuaHost;

pub fn install() -> Option<PathBuf> {
	pz_core::local_config::oracle_install()
		.ok()
		.filter(|path| path.join("media/lua/shared").is_dir())
}

/// The items put on one after the other by the dressing rules, as a character wears them or has them as body visuals.
pub fn items_of_types(
	lua: &LuaHost,
	install: &Path,
	item_types: &[&str],
) -> Vec<WornItem> {
	let locations = lua.body_locations().human().expect("Human").clone();
	let world = AppearanceWorld::load(install).unwrap();
	let defaults = lua.default_clothing();
	let dresser = Dresser {
		data: &world.data,
		scripts: &world.scripts,
		locations: &locations,
		defaults: &defaults,
		settings: DressSettings::default(),
	};
	let mut rng = WorldRng::from_seed(1);
	let mut worn = WornItems::default();
	for item_type in item_types {
		dresser.wear_item_type(item_type, &mut rng, &mut worn).expect("the item is worn");
	}
	worn.items
}

/// The assembly of a bald woman wearing `worn` with `visuals` as her body visuals.
pub fn assembly_of(
	lua: &LuaHost,
	install: &Path,
	worn: &[&str],
	visuals: &[&str],
) -> CharacterAssembly {
	let locations: BodyLocations = lua.body_locations().human().expect("Human").clone();
	let world = AppearanceWorld::load(install).unwrap();
	let worn = WornItems {
		items: items_of_types(lua, install, worn),
	};
	let body_visuals = items_of_types(lua, install, visuals);
	assemble_character(&AssemblyInputs {
		data: &world.data,
		locations: &locations,
		female: true,
		skin_index: 0,
		has_body_hair: false,
		worn: &worn,
		body_visuals: &body_visuals,
		head: HairLook {
			hair_style: "Bald",
			beard_style: None,
			hair_colour: Tint::WHITE,
			beard_colour: Tint::WHITE,
		},
	})
}
