//! The Lua class `zombie.characters.Stats`.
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
use crate::support::params::{FLOAT, class};

pub const LONG_NAME: &str = "zombie.characters.Stats";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Stats", LONG_NAME)
		.method("get", &[class("CharacterStat")], "float", |c| {
			let world = c.host.world()?;
			let value = world.stat(c.this_character()?, c.stat_arg(0)?).map_err(fail)?;
			Ok(Return::Float(value))
		})
		.method("set", &[class("CharacterStat"), FLOAT], "boolean", |c| {
			let (handle, stat) = (c.this_character()?, c.stat_arg(0)?);
			c.host.world_mut()?.set_stat(handle, stat, c.float(1)).map_err(fail)?;
			Ok(Return::Bool(true))
		})
		.build()
}
