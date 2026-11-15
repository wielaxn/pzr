//! The Lua class `zombie.iso.IsoWorld`.
//!
//! The stand-ins a scenario needs around the sim: the cell and its squares, the world object, the survivor
//! factory, body locations and the profession definitions.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::ClassDef;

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
	with_world_zone_members(with_world_setup_members(class)).build()
}
