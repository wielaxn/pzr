//! How a zombie looks: a person dressed in the garments the simulation drew for it, on a zombie skin (spec `render/models-assembly.md` MA17,
//! `render/models-materials.md` MM1 to MM3).
//!
//! The simulation draws a zombie's clothes once (`ZombieClothes`: the garments for the renderer, their defense for the melee hits). This reads that record with
//! the same assembly and texture composer as the played character; only the skin file differs (`M_ZedBody01_level1` and the like, named by the zombie
//! testbed's skin rules).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use pz_actors::looks::dressing::worn::WornItems;
use pz_actors::looks::install_world::AppearanceWorld;
use pz_actors::{ZombieClothes, ZombieDressing};
use pz_core::rng::WorldRng;
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::CharacterLook;
use pz_render_shared::character_model::compose::{ComposerPictures, load_composer_pictures};

use crate::play::look_choice::LookChoice;
use crate::play::player_look::{PlayerLook, assemble_worn, look_from_assembly};
use crate::play::zombie_commands::DEFAULT_OUTFIT;

/// The seed of the draws [`build_zombie_look`] dresses with, so a test and a tool always get the same zombie.
const TOOL_SEED: u64 = 1;

/// What dresses zombies for the game: the install's files and the Lua's tables, read once. The game keeps it as the simulation's [`ZombieDressing`] resource, so
/// the simulation and the renderer read the same files.
pub fn zombie_dressing_of(
	lua: &LuaHost,
	install: &Path,
) -> Result<ZombieDressing, String> {
	let locations = lua
		.body_locations()
		.human()
		.ok_or("the shipped Lua defined no Human body location group")?
		.clone();
	Ok(ZombieDressing::new(
		Arc::new(AppearanceWorld::load(install)?),
		locations,
		lua.default_clothing(),
	))
}

/// The looks of the zombies the window draws, made once for each set of garments on each skin.
pub struct ZombieLooks {
	pictures: ComposerPictures,
	made: HashMap<String, Option<Arc<CharacterLook>>>,
}

impl ZombieLooks {
	/// Opens the composer's pictures of the install.
	pub fn new(install: &Path) -> Result<ZombieLooks, String> {
		Ok(ZombieLooks {
			pictures: load_composer_pictures(install)?,
			made: HashMap::new(),
		})
	}

	/// The look of a zombie in `clothes` on the skin texture `skin_texture` (a file of `media/textures/Body`, without the extension), with its body texture
	/// composed.
	// pzr:dev D1503 a zombie is drawn in the outfit's clothes with the character's fixed short hair and no beard or body hair; the stock draws its hair and beard by the outfit's chances
	pub fn dress(
		&mut self,
		dressing: &ZombieDressing,
		clothes: &ZombieClothes,
		female: bool,
		skin_texture: &str,
	) -> Result<PlayerLook, String> {
		let mut choice = LookChoice::in_outfit(DEFAULT_OUTFIT);
		choice.female = female;
		let mut assembly =
			assemble_worn(dressing.locations(), dressing.appearance(), &clothes.worn, &choice)?;
		assembly.skin_texture = skin_texture.to_owned();
		look_from_assembly(assembly, &mut self.pictures)
	}

	/// The look of such a zombie, made the first time it is asked for. A look that cannot be made is told once on the error output and the zombie is drawn
	/// as the plain body.
	pub fn look(
		&mut self,
		dressing: &ZombieDressing,
		clothes: &ZombieClothes,
		female: bool,
		skin_texture: &str,
	) -> Option<Arc<CharacterLook>> {
		let key = look_key(&clothes.worn, female, skin_texture);
		if let Some(made) = self.made.get(&key) {
			return made.clone();
		}
		let made = match self.dress(dressing, clothes, female, skin_texture) {
			Ok(made) => Some(made.look),
			Err(why) => {
				eprintln!("WARNING: zombie look {key}: {why}");
				None
			}
		};
		self.made.insert(key, made.clone());
		made
	}
}

/// What a look is cached under: the garments with everything that makes them look different, the sex and the skin.
fn look_key(
	worn: &WornItems,
	female: bool,
	skin_texture: &str,
) -> String {
	let garments: Vec<String> = worn
		.items
		.iter()
		.map(|garment| {
			format!(
				"{}/{}/{}/{}/{}/{}/{}/{:?}",
				garment.item_type,
				garment.hue,
				garment.tint.red,
				garment.tint.green,
				garment.tint.blue,
				garment.base_texture,
				garment.texture_choice,
				garment.decal,
			)
		})
		.collect();
	format!("{skin_texture}/{female}/{}", garments.join(","))
}

/// Dresses one zombie of `outfit` for a test or a tool: the simulation's own dressing with a fixed seed, the install read for this one call. The game does
/// not use it: its zombies are drawn from the record the simulation made.
pub fn build_zombie_look(
	lua: &LuaHost,
	install: &Path,
	outfit: &str,
	female: bool,
	skin_texture: &str,
) -> Result<PlayerLook, String> {
	let dressing = zombie_dressing_of(lua, install)?;
	let clothes = dressing.dress_outfit(outfit, female, &mut WorldRng::from_seed(TOOL_SEED));
	ZombieLooks::new(install)?.dress(&dressing, &clothes, female, skin_texture)
}
