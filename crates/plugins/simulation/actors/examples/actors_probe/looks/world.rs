//! One game run's appearance data for the dressing draws: the install plus a set of invented mods, with the
//! clothing scripts.

use std::path::{Path, PathBuf};

use pz_actors::looks::dressing::scripts::ClothingScripts;
use pz_data::script::script_sources;
use pz_data_appearance::{AppearanceData, AppearanceSource, DiskFolder};
use pz_data_items::item_world::load_item_world;

pub struct World {
	pub data: AppearanceData,
	pub scripts: ClothingScripts,
}

impl World {
	/// The install and the mods (id and folder) in load order.
	pub fn load(
		install: &Path,
		mods: &[(String, PathBuf)],
	) -> Result<World, String> {
		let mut sources = vec![AppearanceSource::base_game(DiskFolder::new(install))];
		sources.extend(mods.iter().map(|(id, folder)| AppearanceSource::mod_folder(id, folder)));
		let data = AppearanceData::load(&sources);
		let loaded = load_item_world(&script_sources(install, mods)).map_err(|e| e.to_string())?;
		let scripts = ClothingScripts::from_catalog(&loaded.items.catalog);
		Ok(World {
			data,
			scripts,
		})
	}
}
