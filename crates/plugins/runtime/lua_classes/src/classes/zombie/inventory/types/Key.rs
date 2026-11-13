//! The Lua class `zombie.inventory.types.Key`: keys and padlocks. The key id they carry is a member of every item (spec: sim/inventory-engine.md CR7).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.inventory.types.Key";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Key", LONG_NAME).parent("InventoryItem").build()
}
