//! The Lua class `zombie.inventory.types.Clothing`.
//!
//! `InventoryItem` and its kinds: bags (`InventoryContainer`), food, drainables, weapons and clothing (spec
//! items-containers W, F, D, K; movement-combat C2, F1).
//!
//! An item of the world is one `Target::Item`; the class Lua sees depends on what the item is ([`item_class`]), and a
//! kind's class inherits the methods of `InventoryItem`.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.inventory.types.Clothing";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Clothing", LONG_NAME).parent("InventoryItem").build()
}
