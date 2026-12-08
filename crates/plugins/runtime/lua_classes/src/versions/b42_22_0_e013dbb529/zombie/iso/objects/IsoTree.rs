//! The Lua class `zombie.iso.objects.IsoTree`: a tree of the map, with its health and size and the blow of a weapon the shipped chop action makes (spec:
//! sim/weapon-melee.md WM13).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::tree_members::tree_members;

pub const LONG_NAME: &str = "zombie.iso.objects.IsoTree";

pub fn build(host: &Rc<Host>) -> ClassDef {
	tree_members(ClassBuilder::new(host, "IsoTree", LONG_NAME).parent("IsoObject")).build()
}
