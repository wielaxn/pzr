//! The Lua class `zombie.scripting.logic.ItemCodeOnCreate`: the engine's own creation functions, named by the `OnCreate` entry of item scripts
//! (spec: sim/item-oncreate.md). Each is a static function of one item that returns nothing; the list is in
//! [`item_hooks`](crate::support::item_hooks).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::item_hooks::CREATION_FUNCTIONS;
use crate::support::params::{class, nothing};

pub const LONG_NAME: &str = "zombie.scripting.logic.ItemCodeOnCreate";
const CLASS_NAME: &str = "ItemCodeOnCreate";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let mut builder = ClassBuilder::new(host, CLASS_NAME, LONG_NAME);
	for &(name, run) in CREATION_FUNCTIONS {
		builder = builder.static_fn(name, &[class("InventoryItem")], "void", move |c| {
			run(c)?;
			nothing()
		});
	}
	builder.build()
}
