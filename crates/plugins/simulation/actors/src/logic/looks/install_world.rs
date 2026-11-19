//! The appearance files and item scripts of an install, read for dressing. spec: data.clothing.outfits.001.

use std::path::Path;

use pz_data::script::{read_all_script_files, script_sources};
use pz_data_appearance::hair::Sex;
use pz_data_appearance::{AppearanceData, AppearanceSource, DiskFolder};
use pz_data_items::item_world::load_item_world;
use pz_data_presentation::model_scripts::{ModelCatalog, ModelReader};

use super::dressing::scripts::ClothingScripts;

/// What dressing a character reads from the install: the clothing, hair, beard and outfit files, and the item scripts that give each clothing
/// file its item and body location.
pub struct AppearanceWorld {
	pub data: AppearanceData,
	pub scripts: ClothingScripts,
	/// The model scripts (`media/scripts/generated/models_*.txt`): the meshes, textures, scales and attachments of the models items are drawn with.
	pub models: ModelCatalog,
}

impl AppearanceWorld {
	/// Reads the files of the install at run time (they are never copied into the repository).
	pub fn load(install: &Path) -> Result<AppearanceWorld, String> {
		let data = AppearanceData::load(&[AppearanceSource::base_game(DiskFolder::new(install))]);
		let sources = script_sources(install, &[]);
		let items = load_item_world(&sources).map_err(|e| e.to_string())?;
		Ok(AppearanceWorld {
			data,
			scripts: ClothingScripts::from_catalog(&items.items.catalog),
			models: read_model_scripts(&sources)?,
		})
	}

	/// The names of the hair styles the install lists for a sex, in the file's order.
	pub fn hair_style_names(
		&self,
		female: bool,
	) -> Vec<&str> {
		let sex = if female {
			Sex::Female
		} else {
			Sex::Male
		};
		self.data.hair.list(sex).iter().map(|style| style.name.as_str()).collect()
	}
}

/// The model scripts of every script file of the sources.
fn read_model_scripts(sources: &[pz_data::script::ScriptSource]) -> Result<ModelCatalog, String> {
	let mut reader = ModelReader::default();
	read_all_script_files(sources, |module, origin| reader.read_module(module, origin))
		.map_err(|e| e.to_string())?;
	Ok(reader.finish())
}
