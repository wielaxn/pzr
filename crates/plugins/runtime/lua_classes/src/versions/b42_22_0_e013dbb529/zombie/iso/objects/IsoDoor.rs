//! The Lua class `zombie.iso.objects.IsoDoor`: a door of the map, with the toggle a character makes and the locks (spec: sim/world-interaction.md WI5 to
//! WI8).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::door_members::door_members;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.objects.IsoDoor";

pub fn build(host: &Rc<Host>) -> ClassDef {
	door_members(ClassBuilder::new(host, "IsoDoor", LONG_NAME).parent("IsoObject")).build()
}
