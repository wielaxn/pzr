//! The Lua class `zombie.characters.SurvivorDesc`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::{class, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.SurvivorDesc";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "SurvivorDesc", LONG_NAME)
		.method("setProfessionSkills", &[class("CharacterProfessionDefinition")], "void", |c| {
			let handle = c.this_character()?;
			let Some(Target::Profession(at)) = c.target_arg(0)? else {
				return Err(fail("not a profession definition"));
			};
			let boosts = c.host.professions()[at as usize].boosts.clone();
			c.host.world_mut()?.choose_profession(handle, boosts).map_err(fail)?;
			nothing()
		})
		.build()
}
