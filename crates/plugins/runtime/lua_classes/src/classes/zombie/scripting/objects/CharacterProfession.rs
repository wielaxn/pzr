//! The Lua class `zombie.scripting.objects.CharacterProfession`.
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

pub const LONG_NAME: &str = "zombie.scripting.objects.CharacterProfession";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "CharacterProfession", LONG_NAME)
		.describe(|host, target| match target {
			Target::ProfessionType(at) => host.professions()[at as usize].id.clone(),
			_ => String::new(),
		})
		.build()
}
