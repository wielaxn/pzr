//! The item scripts and fluids a world makes items from.

use std::sync::Arc;

use crate::logic::environment::ItemEnvironment;
use crate::logic::food::WorldAgeHours;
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
		now: WorldAgeHours,
	) -> Result<ItemId, String> {
		self.environment()?.make_item(store, full_type, now)
	}
}
