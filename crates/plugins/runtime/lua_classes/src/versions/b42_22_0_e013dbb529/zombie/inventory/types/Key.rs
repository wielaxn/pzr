//! The Lua class `zombie.inventory.types.Key`: keys and padlocks. The key id they carry is a member of every item (spec: sim/inventory-engine.md CR7).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::{INT, class, nothing};

pub const LONG_NAME: &str = "zombie.inventory.types.Key";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Key", LONG_NAME)
		.describe_as_item()
		.parent("InventoryItem")
		// pzr:dev D545 the doors a key opens are not outlined in the world when the key is hovered: the call does nothing
		.static_fn("setHighlightDoors", &[INT, class("InventoryItem")], "void", |_| nothing())
		.build()
}
