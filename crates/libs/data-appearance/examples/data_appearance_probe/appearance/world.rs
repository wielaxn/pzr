//! One game run's appearance data: the install plus a set of invented mods, with the item scripts and the translator.

use std::path::{Path, PathBuf};

use pz_data::script::script_sources;
use pz_data_appearance::{AppearanceData, AppearanceSource, DiskFolder};
use pz_data_items::item_world::{ItemWorld, load_item_world};
use pz_data_text::translations::translator::{TranslationSources, Translator};

/// The language the oracle ran in.
const ORACLE_LANGUAGE: &str = "EN";
/// Where the game's and a mod's translation tables are.
const TRANSLATE_FOLDER: &str = "media/lua/shared/Translate";
const MOD_FOLDERS: [&str; 2] = ["common", "42"];

pub struct World {
	pub sources: Vec<AppearanceSource>,
	pub data: AppearanceData,
	pub loaded: ItemWorld,
	pub translator: Translator,
}

impl World {
	/// The install and the mods (id and folder) in load order.
	pub fn load(install: &Path, mods: &[(String, PathBuf)]) -> Result<World, String> {
		let mut sources = vec![AppearanceSource::base_game(DiskFolder::new(install))];
		sources.extend(
			mods.iter()
				.map(|(id, folder)| AppearanceSource::mod_folder(id, folder)),
		);
		let data = AppearanceData::load(&sources);
		let loaded = load_item_world(&script_sources(install, mods)).map_err(|e| e.to_string())?;
		let translation_sources = TranslationSources {
			game_root: install.join(TRANSLATE_FOLDER),
			mod_roots: mods
				.iter()
				.flat_map(|(_, folder)| {
					MOD_FOLDERS
						.iter()
						.map(|sub| folder.join(sub).join(TRANSLATE_FOLDER))
				})
				.collect(),
		};
		let (translator, failure) =
			Translator::load(&translation_sources, &[ORACLE_LANGUAGE.to_owned()], None);
		if let Some(failure) = failure {
			return Err(format!("translations: {}", failure.reason));
		}
		Ok(World {
			sources,
			data,
			loaded,
			translator,
		})
	}

	/// `getText(key)`: the translation, or the key itself when the language has none.
	pub fn text_of(&self, key: &str) -> String {
		self.translator
			.get_text(key, &[])
			.unwrap_or_else(|_| key.to_owned())
	}
}
