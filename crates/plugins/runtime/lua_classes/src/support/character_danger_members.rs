//! What the shipped Lua reads and sets on a character in the danger chain: the hit reaction, the knock-down and drag-down flags, the melee modifier
//! and the antibiotic power (spec ui/body-and-moodles section 4, player-danger DG2, DG4, DG9, DG10, DG12).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::zombie_attack::thresholds::melee_modifier;
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::player;
use crate::support::character_variables::{change_variables, variable_flag, variable_text};
use crate::support::host::fail;
use crate::support::params::{BOOLEAN, FLOAT, TEXT, nothing};
use pz_actors::ScriptVariable;

/// The animation variables the reaction and the knock-down live in.
const HIT_REACTION_VARIABLE: &str = "hitreaction";
const KNOCKED_DOWN_VARIABLE: &str = "bKnockedDown";

fn change_body(c: &Ctx<'_, '_>, change: impl FnOnce(&mut BodyHealth)) -> Result<(), Exception> {
	let character = player(c)?;
	c.host
		.world_mut()?
		.change_part(character, change)
		.map_err(fail)
}

fn read_body<R>(c: &Ctx<'_, '_>, read: impl FnOnce(&BodyHealth) -> R) -> Result<R, Exception> {
	let character = player(c)?;
	Ok(read(
		&c.host
			.world()?
			.part::<BodyHealth>(character)
			.unwrap_or_default(),
	))
}

/// The weapon level the melee modifier reads: none for bare hands and an item that is no weapon.
fn weapon_level(c: &Ctx<'_, '_>) -> Result<Option<u8>, Exception> {
	let character = player(c)?;
	Ok(c.host.world()?.weapon_level(character).ok())
}

/// The members of `IsoGameCharacter` of the danger chain.
pub fn character_danger_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getHitReaction", &[], "String", |c| {
		Ok(Return::Text(variable_text(
			c.host,
			player(c)?,
			HIT_REACTION_VARIABLE,
		)?))
	})
	.method("setHitReaction", &[TEXT], "void", |c| {
		let text = c.text(0)?.to_owned();
		change_variables(c.host, player(c)?, |variables| {
			variables.set_followed(HIT_REACTION_VARIABLE, ScriptVariable::Text(text))
		})?;
		nothing()
	})
	.method("isKnockedDown", &[], "boolean", |c| {
		Ok(Return::Bool(variable_flag(
			c.host,
			player(c)?,
			KNOCKED_DOWN_VARIABLE,
		)?))
	})
	.method("setKnockedDown", &[BOOLEAN], "void", |c| {
		let on = c.bool(0);
		change_variables(c.host, player(c)?, |variables| {
			variables.set_followed(KNOCKED_DOWN_VARIABLE, ScriptVariable::Flag(on))
		})?;
		nothing()
	})
	.method("isDeathDragDown", &[], "boolean", |c| {
		Ok(Return::Bool(read_body(c, |body| body.death.dragged_down)?))
	})
	.method("setDeathDragDown", &[BOOLEAN], "void", |c| {
		let on = c.bool(0);
		change_body(c, |body| body.death.dragged_down = on)?;
		nothing()
	})
	.method("getMeleeCombatMod", &[], "int", |c| {
		Ok(Return::Int(i64::from(melee_modifier(weapon_level(c)?))))
	})
	.method("getReduceInfectionPower", &[], "float", |c| {
		Ok(Return::Float(read_body(c, |body| {
			body.reduce_infection_power
		})?))
	})
	.method("setReduceInfectionPower", &[FLOAT], "void", |c| {
		let power = c.float32(0);
		change_body(c, |body| body.reduce_infection_power = power)?;
		nothing()
	})
}
