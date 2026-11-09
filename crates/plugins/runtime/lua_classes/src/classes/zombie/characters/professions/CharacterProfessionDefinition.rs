//! The Lua class `zombie.characters.professions.CharacterProfessionDefinition`.
//!
//! The stand-ins a scenario needs around the sim: the cell and its squares, the world object, the survivor
//! factory, body locations and the profession definitions.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.professions.CharacterProfessionDefinition";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "CharacterProfessionDefinition", LONG_NAME)
		.static_fn("getProfessions", &[], "ArrayList", |c| {
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::ProfessionList))
		})
		.method("getType", &[], "CharacterProfession", |c| match c.this()? {
			Target::Profession(at) => {
				let world = c.host.world()?;
				Ok(c.host.object(&world, Target::ProfessionType(at)))
			}
			_ => Err(fail("not a profession definition")),
		})
		.build()
}
