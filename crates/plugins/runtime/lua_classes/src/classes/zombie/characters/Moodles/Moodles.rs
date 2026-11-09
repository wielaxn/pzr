//! The Lua class `zombie.characters.Moodles.Moodles`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::class;

pub const LONG_NAME: &str = "zombie.characters.Moodles.Moodles";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Moodles", LONG_NAME)
		.method("getMoodleLevel", &[class("MoodleType")], "int", |c| {
			let world = c.host.world()?;
			let level = world.moodle_level(c.this_character()?, c.moodle_arg(0)?).map_err(fail)?;
			Ok(Return::Int(i64::from(level)))
		})
		.build()
}
