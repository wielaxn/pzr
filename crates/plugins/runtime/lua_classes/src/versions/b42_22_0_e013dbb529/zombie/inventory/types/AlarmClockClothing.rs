//! The Lua class `zombie.inventory.types.AlarmClockClothing`: an item of this kind has the members of `Clothing` and none of its own yet.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.inventory.types.AlarmClockClothing";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "AlarmClockClothing", LONG_NAME)
		.describe_as_item()
		.parent("Clothing")
		.build()
}
