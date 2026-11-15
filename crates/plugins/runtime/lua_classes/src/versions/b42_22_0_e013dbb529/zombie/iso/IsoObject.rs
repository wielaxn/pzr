//! The Lua class `zombie.iso.IsoObject`: what every object of a square is (spec: containers-moveables.md C1 to C3, world-containers.md WC1 to WC3).
//!
//! The members here name an object's containers and the sprite an object made by name stands for; the classes of the more particular objects (the
//! world item object, the characters) inherit them.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::object_highlight_members::object_highlight_members;
use crate::support::object_members::{constructors, container_members, identity_members};

pub const LONG_NAME: &str = "zombie.iso.IsoObject";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = constructors(ClassBuilder::new(host, "IsoObject", LONG_NAME));
	object_highlight_members(identity_members(container_members(b))).build()
}
