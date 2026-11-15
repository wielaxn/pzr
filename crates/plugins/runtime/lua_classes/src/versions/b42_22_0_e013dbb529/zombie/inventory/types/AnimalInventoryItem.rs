//! The Lua class `zombie.inventory.types.AnimalInventoryItem`: an item of this kind has the members of `InventoryItem` and none of its own yet.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.inventory.types.AnimalInventoryItem";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "AnimalInventoryItem", LONG_NAME)
		.describe_as_item()
		.parent("InventoryItem")
		.build()
}
