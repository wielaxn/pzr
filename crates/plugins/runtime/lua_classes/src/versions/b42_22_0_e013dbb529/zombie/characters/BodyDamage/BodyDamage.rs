//! The Lua class `zombie.characters.BodyDamage.BodyDamage`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::body_parts::BodyPart;

use crate::support::body_damage_part_members::body_damage_part_members;
use crate::support::builder::ClassBuilder;
use crate::support::client::state_class::object;
use crate::support::character_events::object_value;
use crate::support::host::{Host, fail};
use crate::support::params::{FLOAT, class, nothing};
use crate::support::world_calls::WorldCalls;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.BodyDamage";

pub fn build(host: &Rc<Host>) -> ClassDef {
	body_damage_part_members(ClassBuilder::new(host, "BodyDamage", LONG_NAME))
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
		.method("getHealth", &[], "float", |c| Ok(Return::Float(overall_health(c)?)))
		.method("getOverallBodyHealth", &[], "float", |c| Ok(Return::Float(overall_health(c)?)))
		.method("calculateOverallHealth", &[], "void", |c| {
			let character = c.this_character()?;
			let mut world = c.host.world_mut()?;
			let overall = world.injuries_mut(character).map_err(fail)?.overall_health();
			world.change_part(character, |body: &mut BodyHealth| body.overall = overall).map_err(fail)?;
			nothing()
		})
		.method("getNumPartsBleeding", &[], "int", |c| {
			let character = c.this_character()?;
			let world = c.host.world()?;
			let injuries = world.injuries_mut(character).map_err(fail)?;
			let bleeding = BodyPart::ALL.iter().filter(|&&part| injuries.part(part).bleeding).count();
			Ok(Return::Int(bleeding as i64))
		})
		.method("AddGeneralHealth", &[FLOAT], "void", |c| {
			let character = c.this_character()?;
			let world = c.host.world()?;
			world.injuries_mut(character).map_err(fail)?.add_general_health(c.float(0));
			nothing()
		})
		.method("ReduceGeneralHealth", &[FLOAT], "void", |c| {
			let character = c.this_character()?;
			let world = c.host.world()?;
			world.injuries_mut(character).map_err(fail)?.reduce_general_health(c.float(0));
			nothing()
		})
		.method("RestoreToFullHealth", &[], "void", |c| {
			let character = c.this_character()?;
			let mut world = c.host.world_mut()?;
			world.injuries_mut(character).map_err(fail)?.restore_full_health();
			world.change_part(character, |body: &mut BodyHealth| *body = BodyHealth::default()).map_err(fail)?;
			nothing()
		})
		// pzr:dev D1708 `BodyDamage:Update` runs one whole update of the character (the statistics and movement rules too), not the body's part of it alone
		.method("Update", &[], "void", |c| {
			let character = c.this_character()?;
			c.host.world_mut()?.update_one(character).map_err(fail)?;
			nothing()
		})
		// pzr:dev D416 a pill taken uses up one dose and does nothing to the body: no rule of what each kind of pill does (pain, sleep, mood, infection) is specified
		.method("JustTookPill", &[class("InventoryItem")], "void", |c| {
			let pill = c.item_arg(0)?;
			c.host.world_mut()?.items_mut().use_up_one(pill);
			nothing()
		})
		.build()
}

/// The body's overall health as the last update or `calculateOverallHealth` left it (injury-medicine P2).
fn overall_health(c: &crate::support::builder::Ctx<'_, '_>) -> Result<f32, pz_lua::Exception> {
	let character = c.this_character()?;
	let world = c.host.world()?;
	Ok(world.part::<BodyHealth>(character).map_err(fail)?.overall)
}
