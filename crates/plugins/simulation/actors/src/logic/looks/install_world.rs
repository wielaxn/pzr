//! The appearance files and item scripts of an install, read for dressing. spec: data.clothing.outfits.001.

use std::path::Path;

use pz_data::script::script_sources;
use pz_data_appearance::hair::Sex;
use pz_data_appearance::{AppearanceData, AppearanceSource, DiskFolder};
use pz_data_items::item_world::load_item_world;

use super::dressing::scripts::ClothingScripts;

/// What dressing a character reads from the install: the clothing, hair, beard and outfit files, and the item scripts that give each clothing
/// file its item and body location.
pub struct AppearanceWorld {
	pub data: AppearanceData,
	pub scripts: ClothingScripts,
}

impl AppearanceWorld {
	/// Reads the files of the install at run time (they are never copied into the repository).
	pub fn load(install: &Path) -> Result<AppearanceWorld, String> {
		let data = AppearanceData::load(&[AppearanceSource::base_game(DiskFolder::new(install))]);
		let items = load_item_world(&script_sources(install, &[])).map_err(|e| e.to_string())?;
		Ok(AppearanceWorld {
			data,
			scripts: ClothingScripts::from_catalog(&items.items.catalog),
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
