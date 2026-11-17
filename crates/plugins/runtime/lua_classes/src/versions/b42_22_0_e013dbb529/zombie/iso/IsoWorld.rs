//! The Lua class `zombie.iso.IsoWorld`.
//!
//! The stand-ins a scenario needs around the sim: the cell and its squares, the world object, the survivor
//! factory, body locations and the profession definitions.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::{ClassDef, Constant, Return};

use crate::support::builder::ClassBuilder;
use crate::support::client::world_setup_members::with_world_setup_members;
use crate::support::client::world_zone_members::with_world_zone_members;
use crate::support::host::Host;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.iso.IsoWorld";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let class =
		ClassBuilder::new(host, "IsoWorld", LONG_NAME).method("getCell", &[], "IsoCell", |c| {
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::Cell))
		});
	// pzr:dev D677 only `WorldVersion` and `getWorldVersion` are given of the save version constants; the load screen compares a folder's version with it
	let class = class.static_fn("getWorldVersion", &[], "int", |_| Ok(Return::Int(WORLD_VERSION)));
	let mut def = with_world_zone_members(with_world_setup_members(class)).build();
	def.constants.push(("WorldVersion".to_owned(), Constant::Number(WORLD_VERSION as f64)));
	def
}

/// The save version of build 42.22 (spec/save/layout.md).
const WORLD_VERSION: i64 = 251;
