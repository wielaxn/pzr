//! The Lua class `zombie.characters.BodyDamage.BodyDamage`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use pz_actors::body_parts::BodyPart;

use crate::support::builder::ClassBuilder;
use crate::support::client::state_class::object;
use crate::support::character_events::object_value;
use crate::support::host::{Host, fail};
use crate::support::params::{class, nothing};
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
		.method("getThermoregulator", &[], "Thermoregulator", |c| {
			c.this_character()?;
			Ok(object("Thermoregulator", 0))
		})
		.method("getBodyParts", &[], "ArrayList", |c| {
			let character = c.this_character()?;
			let parts: Vec<_> = BodyPart::ALL
				.iter()
				.map(|&part| object_value(c, Target::BodyPart(character, part)))
				.collect::<Result<_, _>>()?;
			Ok(c.host.client().lists.make("ArrayList", parts))
		})
		// pzr:dev D295 the health of a character reads 100 until the injury rules exist: nothing lowers it yet
		.method("getHealth", &[], "float", |_| Ok(Return::Float(FULL_HEALTH)))
		// pzr:dev D295 the overall health of the body reads 100 until the injury rules exist: no part loses health yet (injury-medicine P2)
		.method("getOverallBodyHealth", &[], "float", |_| Ok(Return::Float(FULL_HEALTH)))
		// pzr:dev D416 a pill taken uses up one dose and does nothing to the body: no rule of what each kind of pill does (pain, sleep, mood, infection) is specified
		.method("JustTookPill", &[class("InventoryItem")], "void", |c| {
			let pill = c.item_arg(0)?;
			c.host.world_mut()?.items_mut().use_up_one(pill);
			nothing()
		})
		.build()
}

/// The health of an unhurt character (spec/sim/player-creation.md PX2).
const FULL_HEALTH: f32 = 100.0;
