//! The Lua class `zombie.scripting.objects.ItemBodyLocation`.
//!
//! The stand-ins a scenario needs around the sim: the cell and its squares, the world object, the survivor
//! factory, body locations and the profession definitions.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.scripting.objects.ItemBodyLocation";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ItemBodyLocation", LONG_NAME)
		.describe(|host, target| match target {
			Target::Location(at) => host.location_name(at),
			_ => String::new(),
		})
		.build()
}
