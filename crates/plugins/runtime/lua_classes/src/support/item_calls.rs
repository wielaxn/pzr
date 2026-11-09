//! Helpers shared by the class files that were one file in the first sim API (support/sim_item.rs).

use pz_items::inventory::{Item, ItemId};
use pz_lua::Exception;

use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::target::Target;

/// The class Lua sees for an item.
pub fn item_class(item: &Item) -> &'static str {
	if item.inner_container().is_some() {
		"InventoryContainer"
	} else if item.food().is_some() {
		"Food"
	} else if item.drainable().is_some() {
		"DrainableComboItem"
	} else if item.weapon().is_some() {
		"HandWeapon"
	} else if item.body_location().is_some() {
		"Clothing"
	} else {
		"InventoryItem"
	}
}

pub(crate) fn this_item(c: &Ctx<'_, '_>) -> Result<ItemId, Exception> {
	match c.this()? {
		Target::Item(item) => Ok(item),
		_ => Err(fail("not an item")),
	}
}
