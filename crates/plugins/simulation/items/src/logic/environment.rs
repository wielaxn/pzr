//! The loaded item and fluid data a game needs to make items: the item catalog and the fluid book.
//!
//! The simulation holds one of these and makes items from it by full type name (`Base.Axe`), so it never has to
//! name the data crate's types itself.

use std::path::Path;

use pz_data::script::script_sources;
use pz_data_items::item_world::load_item_world;
use pz_data_items::items::ItemCatalog;

use crate::logic::fluids::FluidBook;
use crate::logic::food::WorldAgeHours;
use crate::logic::inventory::{ItemId, ItemStore};

/// Every item script and fluid of the game and its mods.
pub struct ItemEnvironment {
	/// The item scripts by full type name.
	pub catalog: ItemCatalog,
	/// The fluids and their rules.
	pub fluids: FluidBook,
}

impl ItemEnvironment {
	/// Reads the base game's scripts from an install folder. Mods are not read here.
	pub fn load_install(install: &Path) -> Result<ItemEnvironment, String> {
		let loaded = load_item_world(&script_sources(install, &[])).map_err(|e| e.to_string())?;
		Ok(ItemEnvironment {
			catalog: loaded.items.catalog,
			fluids: FluidBook::from_catalog(&loaded.fluids),
		})
	}

	/// Makes a new item of the given full type (`Base.Axe`) in `store` at world age `now`, outside every container.
	pub fn make_item(
		&self,
		store: &mut ItemStore,
		full_type: &str,
		now: WorldAgeHours,
	) -> Result<ItemId, String> {
		let script = self.catalog.get(full_type).ok_or_else(|| format!("no item {full_type}"))?;
		Ok(store.create_item(script, &self.catalog, now))
	}
}
