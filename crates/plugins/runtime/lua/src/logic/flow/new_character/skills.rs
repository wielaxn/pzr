//! The skill levels of the new character: the traits and the description's boosts raise them one level at a time, each step fires `LevelPerk`, which the
//! shipped Lua answers (it rewrites the Fitness and Strength traits and learns the recipes a level unlocks) (spec/sim/player-creation.md PS3, PS4).

use pz_actors::creation::skill_plan::{SkillPlan, plan_skills};
use pz_actors::ecs::components::skills::Skills;
use pz_actors::perks::Perk;
use pz_entities::hecs::Entity;
use pz_lua::{LuaError, Value};
use pz_lua_classes::support::host::Host;

use super::inputs::CreationInputs;
use crate::logic::flow::context::FlowContext;
use crate::logic::host::EventError;

const EVENT_LEVEL_PERK: &str = "LevelPerk";
/// The fourth argument of the level event: the experience buffer is on.
const WITH_BUFFER: bool = true;

/// PS3: the plan for the boosts of the traits and of the description's boost map.
pub fn plan_for(inputs: &CreationInputs) -> SkillPlan {
	let mut boosts: Vec<(Perk, i32)> = inputs
		.trait_definitions
		.iter()
		.flat_map(|definition| definition.xp_boosts.iter())
		.filter_map(|(id, level)| Some((Perk::from_id(id)?, *level)))
		.collect();
	boosts.extend(inputs.description_boosts.iter());
	plan_skills(&boosts)
}

/// Raises the skills by the plan, firing the level event after each step; the character keeps the plan's boost map afterwards and so does the
/// description.
pub fn raise_skills(
	cx: &FlowContext<'_>,
	host: &Host,
	player: Entity,
	player_value: &Value,
	plan: &SkillPlan,
) -> Result<Vec<EventError>, LuaError> {
	let mut errors = Vec::new();
	for step in &plan.steps {
		if let Ok(mut world) = host.world_mut() {
			let _ = world.change_part(player, |skills: &mut Skills| {
				skills.start_at_level(step.perk, step.level);
			});
		}
		let arguments = [
			player_value.clone(),
			perk_value(cx, step.perk)?,
			Value::Number(f64::from(step.level)),
			Value::Bool(WITH_BUFFER),
		];
		errors.extend(cx.fire(EVENT_LEVEL_PERK, &arguments)?);
	}
	keep_boost_map(cx, host, player, plan);
	Ok(errors)
}

/// PS3: the boost map the character keeps is the plan's, and the description is given the same.
fn keep_boost_map(
	cx: &FlowContext<'_>,
	host: &Host,
	player: Entity,
	plan: &SkillPlan,
) {
	if let Ok(mut world) = host.world_mut() {
		let _ = world.change_part(player, |skills: &mut Skills| {
			skills.set_profession(plan.boost_map.clone());
		});
	}
	cx.client.survivor.borrow_mut().boosts = plan.boost_map.clone();
}

/// The Lua object of a skill (`Perks.Aiming`).
fn perk_value(
	cx: &FlowContext<'_>,
	perk: Perk,
) -> Result<Value, LuaError> {
	let answer = cx.lua.eval(&format!("return Perks.{}", perk.id()), "=perk")?;
	Ok(answer.into_iter().next().unwrap_or(Value::Nil))
}
