//! The Lua class `zombie.iso.objects.IsoWindow`: a window of the map, with the toggle a character makes and the locks (spec: sim/world-interaction.md
//! WI11, WI12).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::window_members::window_members;

pub const LONG_NAME: &str = "zombie.iso.objects.IsoWindow";

pub fn build(host: &Rc<Host>) -> ClassDef {
	window_members(ClassBuilder::new(host, "IsoWindow", LONG_NAME).parent("IsoObject")).build()
}
