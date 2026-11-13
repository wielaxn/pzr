//! The item scripts and fluids a world makes items from.

use std::sync::Arc;

use crate::logic::environment::{EmptySuffix, ItemEnvironment, StartedItem};
use crate::logic::inventory::{ItemId, ItemStore};

/// The loaded item scripts and fluids, or nothing in a world that never makes an item by name.
#[derive(Default, Clone)]
pub struct ItemData(pub Option<Arc<ItemEnvironment>>);

impl ItemData {
	/// The scripts, or an error saying there are none.
	pub fn environment(&self) -> Result<Arc<ItemEnvironment>, String> {
		self.0.clone().ok_or_else(|| "no item scripts are loaded".to_owned())
	}

	/// Makes a new item by full type name (`Base.Axe`) at world age `now`, outside every container.
	pub fn make_item(
		&self,
		store: &mut ItemStore,
		full_type: &str,
	) -> Result<ItemId, String> {
		self.environment()?.make_item(store, full_type)
	}

	/// Starts making the item a type text names (CR1, CR2, OC1): nothing for a text that names no item, an error when no scripts are loaded.
	/// The creation function runs before [`ItemData::finish_new_item`].
	pub fn start_item_from_text(
		&self,
		store: &mut ItemStore,
		text: &str,
		empty_suffix: EmptySuffix,
	) -> Result<Option<StartedItem>, String> {
		Ok(self.environment()?.start_item_from_text(store, text, empty_suffix))
	}

	/// Ends the making of an item started with [`ItemData::start_item_from_text`].
	pub fn finish_new_item(
		&self,
		store: &mut ItemStore,
		started: StartedItem,
	) -> Result<(), String> {
		self.environment()?.finish_new_item(store, started);
		Ok(())
	}
}
