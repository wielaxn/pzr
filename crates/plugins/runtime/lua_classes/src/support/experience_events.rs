//! An experience addition and the Lua events it fires (spec `sim/weapon-melee.md` WM19): `LevelPerk` once for each level crossed, then `AddXP` with the amount
//! that went in. The addition changes the world; the events run the listeners, which call back into the world, so a caller fires them with the world
//! not borrowed.

use pz_actors::experience_award::ExperienceChange;
use pz_actors::perks::Perk;
use pz_entities::hecs::Entity;
use pz_lua::{Exception, Lua, Return, Value};

use crate::support::builder::Ctx;
use crate::support::character_events::fire_event;
use crate::support::host::{Host, fail};
use crate::support::perk_facts::member_object;
use crate::support::target::Target;

const LEVEL_PERK: &str = "LevelPerk";
const ADD_XP: &str = "AddXP";

/// An event to fire, with its arguments.
#[derive(Debug, Clone)]
pub struct EventCall {
	pub name: &'static str,
	pub arguments: Vec<Value>,
}

/// Adds `amount` to the character's skill (with the boost or without it) and returns the events the addition fires: none when the addition was blocked.
pub fn add_experience(
	host: &Host,
	lua: &Lua,
	character: Entity,
	perk: Perk,
	amount: f32,
	boost: bool,
) -> Result<Vec<EventCall>, Exception> {
	let change = host.world_mut()?.add_experience(character, perk, amount, boost).map_err(fail)?;
	match change {
		Some(change) => events_of(host, lua, character, &change),
		None => Ok(Vec::new()),
	}
}

/// [`add_experience`] for a class method: the events run at once.
pub fn add_experience_and_fire(
	c: &Ctx<'_, '_>,
	character: Entity,
	perk: Perk,
	amount: f32,
	boost: bool,
) -> Result<(), Exception> {
	for call in add_experience(c.host, c.lua(), character, perk, amount, boost)? {
		fire_event(c, call.name, call.arguments)?;
	}
	Ok(())
}

/// WM19 steps 7 and 9: `LevelPerk(character, perk, level, gained)` for each level crossed, then `AddXP(character, perk, added)`.
fn events_of(
	host: &Host,
	lua: &Lua,
	character: Entity,
	change: &ExperienceChange,
) -> Result<Vec<EventCall>, Exception> {
	let player = object_of(host, lua, Target::Player(character))?;
	let perk = member_object(lua, change.perk.id())
		.ok_or_else(|| fail("the skill has no Perks member"))?;
	let mut calls: Vec<EventCall> = change
		.levels
		.iter()
		.map(|step| EventCall {
			name: LEVEL_PERK,
			arguments: vec![
				player.clone(),
				perk.clone(),
				Value::Number(f64::from(step.level)),
				Value::Bool(step.gained),
			],
		})
		.collect();
	calls.push(EventCall {
		name: ADD_XP,
		arguments: vec![player, perk, Value::Number(f64::from(change.added))],
	});
	Ok(calls)
}

/// The Lua object that stands for a target.
pub fn object_of(
	host: &Host,
	lua: &Lua,
	target: Target,
) -> Result<Value, Exception> {
	let object = {
		let world = host.world()?;
		host.object(&world, target)
	};
	let Return::Object {
		bits,
		class,
	} = object
	else {
		return Err(fail("a target is not an object"));
	};
	lua.make_object(bits, &class).map_err(|error| fail(error.to_string()))
}
