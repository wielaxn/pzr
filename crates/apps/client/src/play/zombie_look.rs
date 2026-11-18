//! How a zombie looks: a person dressed in its outfit on a zombie skin (spec `render/models-assembly.md` MA17, `render/models-materials.md` MM1 to MM3).
//!
//! The zombie is dressed with the same dresser, assembly and texture composer as the played character; only the skin file differs
//! (`M_ZedBody01_level1` and the like, named by the zombie testbed's skin rules).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use pz_actors::looks::install_world::AppearanceWorld;
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::CharacterLook;
use pz_render_shared::character_model::compose::{ComposerPictures, load_composer_pictures};

use crate::play::look_choice::LookChoice;
use crate::play::player_look::{DressingData, PlayerLook, assemble_with, look_from_assembly};

/// What dresses zombies: the install's appearance files and composer pictures, read once, and the looks made so far (a look is made once for an outfit, a
/// sex and a skin).
// pzr:dev D1503 a zombie is dressed in the outfit's clothes with the character's fixed short hair and no beard or body hair; the stock draws its hair and beard by the outfit's chances
pub struct ZombieDresser {
	dressing: DressingData,
	world: AppearanceWorld,
	pictures: ComposerPictures,
	made: HashMap<(String, bool, String), Option<Arc<CharacterLook>>>,
}

impl ZombieDresser {
	/// Reads the install's appearance files and the body locations the booted Lua `lua` built.
	pub fn new(
		lua: &LuaHost,
		install: &Path,
	) -> Result<ZombieDresser, String> {
		Ok(ZombieDresser {
			dressing: DressingData::of(lua)?,
			world: AppearanceWorld::load(install)?,
			pictures: load_composer_pictures(install)?,
			made: HashMap::new(),
		})
	}

	/// Dresses a zombie of `outfit` and `female` on the skin texture `skin_texture` (a file of `media/textures/Body`, without the extension) and composes
	/// its body texture.
	pub fn dress(
		&mut self,
		outfit: &str,
		female: bool,
		skin_texture: &str,
	) -> Result<PlayerLook, String> {
		let mut choice = LookChoice::in_outfit(outfit);
		choice.female = female;
		let mut assembly = assemble_with(&self.dressing, &self.world, &[], &choice)?;
		assembly.skin_texture = skin_texture.to_owned();
		look_from_assembly(assembly, &mut self.pictures)
	}

	/// The look of such a zombie, made the first time it is asked for. A look that cannot be made is told once on the error output and the zombie is drawn
	/// as the plain body.
	pub fn look(
		&mut self,
		outfit: &str,
		female: bool,
		skin_texture: &str,
	) -> Option<Arc<CharacterLook>> {
		let key = (outfit.to_owned(), female, skin_texture.to_owned());
		if let Some(made) = self.made.get(&key) {
			return made.clone();
		}
		let made = match self.dress(outfit, female, skin_texture) {
			Ok(made) => Some(made.look),
			Err(why) => {
				eprintln!("WARNING: zombie look {outfit}: {why}");
				None
			}
		};
		self.made.insert(key, made.clone());
		made
	}
}

/// Dresses one zombie: [`ZombieDresser::dress`] with the install read for this one call.
pub fn build_zombie_look(
	lua: &LuaHost,
	install: &Path,
	outfit: &str,
	female: bool,
	skin_texture: &str,
) -> Result<PlayerLook, String> {
	ZombieDresser::new(lua, install)?.dress(outfit, female, skin_texture)
}
