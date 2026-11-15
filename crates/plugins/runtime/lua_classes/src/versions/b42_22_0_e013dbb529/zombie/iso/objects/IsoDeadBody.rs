//! The Lua class `zombie.iso.objects.IsoDeadBody`: a dead body lying on a square, with the container of its clothes (spec: sim/world-containers.md WC3,
//! WC5, WC24).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::dead_body_members::dead_body_class_members;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.objects.IsoDeadBody";

pub fn build(host: &Rc<Host>) -> ClassDef {
	dead_body_class_members(ClassBuilder::new(host, "IsoDeadBody", LONG_NAME).parent("IsoObject"))
		.build()
}
