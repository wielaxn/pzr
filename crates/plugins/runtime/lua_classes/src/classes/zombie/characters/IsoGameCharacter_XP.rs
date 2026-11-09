//! The Lua class `zombie.characters.IsoGameCharacter$XP`.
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
use crate::support::params::{BOOLEAN, FLOAT, class, nothing};

pub const LONG_NAME: &str = "zombie.characters.IsoGameCharacter$XP";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "XP", LONG_NAME)
		.method("getXP", &[class("Perk")], "float", |c| {
			let world = c.host.world()?;
			let points =
				world.experience_points(c.this_character()?, c.perk_arg(0)?).map_err(fail)?;
			Ok(Return::Float(points))
		})
		.method("AddXP", &[class("Perk"), FLOAT, BOOLEAN, BOOLEAN, BOOLEAN], "void", |c| {
			let (handle, perk) = (c.this_character()?, c.perk_arg(0)?);
			// The fourth argument decides whether the profession, traits and sandbox multipliers apply (spec X1, X2).
			c.host
				.world_mut()?
				.add_experience(handle, perk, c.float32(1), c.bool(3))
				.map_err(fail)?;
			nothing()
		})
		.build()
}
