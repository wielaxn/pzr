//! The Lua class `zombie.characters.BodyDamage.BodyDamage`.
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
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.BodyDamage";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "BodyDamage", LONG_NAME)
		.method("getBodyPart", &[class("BodyPartType")], "BodyPart", |c| {
			let part =
				c.enum_value_arg(0)?.body_part().ok_or_else(|| fail("not a BodyPartType"))?;
			let target = Target::BodyPart(c.this_character()?, part);
			let world = c.host.world()?;
			Ok(c.host.object(&world, target))
		})
		// pzr:dev D295 the health of a character reads 100 until the injury rules exist: nothing lowers it yet
		.method("getHealth", &[], "float", |_| Ok(Return::Float(FULL_HEALTH)))
		.build()
}

/// The health of an unhurt character (spec/sim/player-creation.md PX2).
const FULL_HEALTH: f32 = 100.0;
