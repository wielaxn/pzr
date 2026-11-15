//! The Lua class `zombie.inventory.types.MapItem`: the map items. A new map is the default map, whatever its script (spec: sim/inventory-engine.md CR7,
//! measured: 60 new maps, one value).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.inventory.types.MapItem";
/// The map a new map item shows.
const DEFAULT_MAP_ID: &str = "Default";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "MapItem", LONG_NAME)
		.describe_as_item()
		.parent("InventoryItem")
		.method("getMapID", &[], "String", |_| Ok(Return::Text(DEFAULT_MAP_ID.to_owned())))
		.build()
}
