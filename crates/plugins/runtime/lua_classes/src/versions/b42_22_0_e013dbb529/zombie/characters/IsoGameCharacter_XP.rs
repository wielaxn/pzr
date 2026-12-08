//! The Lua class `zombie.characters.IsoGameCharacter$XP`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_actors::Skills;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::experience_events::add_experience_and_fire;
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, FLOAT, INT, class, nothing};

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
			add_experience_and_fire(c, handle, perk, c.float32(1), c.bool(3))?;
			nothing()
		})
		.method("addXpMultiplier", &[class("Perk"), FLOAT, INT, INT], "void", |c| {
			let (handle, perk) = (c.this_character()?, c.perk_arg(0)?);
			let (value, last_level) = (c.float32(1), c.int32(3));
			c.host
				.world_mut()?
				.change_part(handle, |skills: &mut Skills| {
					skills.add_multiplier(perk, value, last_level)
				})
				.map_err(fail)?;
			nothing()
		})
		.method("setXPToLevel", &[class("Perk"), INT], "void", |c| {
			let (handle, perk) = (c.this_character()?, c.perk_arg(0)?);
			let level = c.int32(1).clamp(0, pz_actors::perks::MAX_LEVEL as i32) as u8;
			c.host
				.world_mut()?
				.change_part(handle, |skills: &mut Skills| skills.start_at_level(perk, level))
				.map_err(fail)?;
			nothing()
		})
		.method("getPerkBoost", &[class("Perk")], "int", |c| {
			let (handle, perk) = (c.this_character()?, c.perk_arg(0)?);
			let skills: Skills = c.host.world()?.part(handle).map_err(fail)?;
			Ok(Return::Int(i64::from(skills.profession().boost_level(perk))))
		})
		.method("getMultiplier", &[class("Perk")], "float", |c| {
			let (handle, perk) = (c.this_character()?, c.perk_arg(0)?);
			let skills: Skills = c.host.world()?.part(handle).map_err(fail)?;
			Ok(Return::Float(skills.multiplier(perk)))
		})
		.build()
}
