//! The Lua class `zombie.characters.Stats`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_actors::extra_stats::ExtraStats;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::{FLOAT, class};

pub const LONG_NAME: &str = "zombie.characters.Stats";

/// spec: weapon.melee.xp.002 (WM16 d): the endurance below which the player is warned, and the danger level.
const ENDURANCE_WARNING: f32 = 0.5;
const ENDURANCE_DANGER_WARNING: f32 = 0.25;

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Stats", LONG_NAME)
		.method("get", &[class("CharacterStat")], "float", |c| {
			let (handle, member) = (c.this_character()?, c.enum_value_arg(0)?);
			let world = c.host.world()?;
			let value = match member.extra_stat() {
				Some(extra) => world.part::<ExtraStats>(handle).map(|stats| stats.get(extra)),
				None => world.stat(handle, c.stat_arg(0)?),
			};
			Ok(Return::Float(value.map_err(fail)?))
		})
		.method("set", &[class("CharacterStat"), FLOAT], "boolean", |c| {
			let (handle, member) = (c.this_character()?, c.enum_value_arg(0)?);
			let mut world = c.host.world_mut()?;
			match member.extra_stat() {
				Some(extra) => world
					.change_part(handle, |stats: &mut ExtraStats| stats.set(extra, c.float(1)))
					.map_err(fail)?,
				None => world.set_stat(handle, c.stat_arg(0)?, c.float(1)).map_err(fail)?,
			}
			Ok(Return::Bool(true))
		})
		.method("getEnduranceWarning", &[], "float", |_| Ok(Return::Float(ENDURANCE_WARNING)))
		.method("getEnduranceDangerWarning", &[], "float", |_| {
			Ok(Return::Float(ENDURANCE_DANGER_WARNING))
		})
		.build()
}
