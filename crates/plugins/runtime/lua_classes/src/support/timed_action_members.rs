//! What the Lua asks of a character about its timed actions: starting one, the stop calls, the stack, and the facts the action classes keep with a
//! character (spec timed-actions TA3, TA6, TA20, "Engine surface").

use pz_actors::StopCall;
use pz_lua::{Exception, ParamType, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::player;
use crate::support::host::fail;
use crate::support::params::{BOOLEAN, class, nothing};
use crate::support::target::Target;
use crate::support::timed_actions::lifecycle::{start_action, stop_call};
use crate::support::timed_actions::stack::actions_of;
use crate::support::timed_actions::stack_list::stack_list;

/// How much longer an action takes than its time: every character in this build takes the time as it is.
const TIMED_ACTION_TIME_MODIFIER: f32 = 1.0;

// pzr:dev D353 a character is never in the instant-action cheat and its timed-action time modifier is 1: the role capability and the cheat switch do not exist yet
/// Adds the members to `IsoGameCharacter`.
pub fn timed_action_members(b: ClassBuilder) -> ClassBuilder {
	let b = starting_and_stopping(b);
	b.method("getCharacterActions", &[], "ArrayList", character_actions)
		.method("getTimedActionToRetrigger", &[], "BaseAction", |c| {
			Ok(Return::Value(c.host.timed_actions().retrigger(player(c)?)))
		})
		.method("setTimedActionToRetrigger", &[ParamType::Object], "void", |c| {
			let character = player(c)?;
			let action = c.value_arg(0).unwrap_or(Value::Nil);
			let id = match c.target_arg(0) {
				Ok(Some(Target::TimedAction(id))) => Some(id),
				_ => None,
			};
			let before = c.host.timed_actions_mut().set_retrigger(character, action, id);
			release_when_gone(c, character, before, id)?;
			nothing()
		})
		.method("isFarming", &[], "boolean", |c| {
			Ok(Return::Bool(c.host.timed_actions().is_farming(player(c)?)))
		})
		.method("setIsFarming", &[BOOLEAN], "void", |c| {
			c.host.timed_actions_mut().set_farming(player(c)?, c.bool(0));
			nothing()
		})
		.method("isTimedActionInstant", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("getTimedActionTimeModifier", &[], "float", |_| {
			Ok(Return::Float(TIMED_ACTION_TIME_MODIFIER))
		})
}

/// The action the slot held before is let go of when it is not the new one and does not run any more (its Lua object was kept for the retrigger).
fn release_when_gone(
	c: &Ctx<'_, '_>,
	character: pz_entities::hecs::Entity,
	before: Option<pz_actors::ActionId>,
	kept: Option<pz_actors::ActionId>,
) -> Result<(), Exception> {
	let Some(old) = before.filter(|old| Some(*old) != kept) else {
		return Ok(());
	};
	if !actions_of(c.host, character)?.contains(&old) {
		c.host.timed_actions_mut().release_table(old);
	}
	Ok(())
}

fn starting_and_stopping(b: ClassBuilder) -> ClassBuilder {
	b.method("StartAction", &[class("LuaTimedActionNew")], "void", |c| {
		let Some(Target::TimedAction(action)) = c.target_arg(0)? else {
			return Err(fail("argument 1 is not a timed action"));
		};
		start_action(c.host, player(c)?, action)?;
		nothing()
	})
	.method("StopAllActionQueue", &[], "void", |c| stop(c, StopCall::Everything))
	.method("StopAllActionQueueWalking", &[], "void", |c| stop(c, StopCall::Walking))
	.method("StopAllActionQueueRunning", &[], "void", |c| stop(c, StopCall::Running))
	.method("StopAllActionQueueAiming", &[], "void", |c| stop(c, StopCall::Aiming))
}

fn stop(
	c: &Ctx<'_, '_>,
	call: StopCall,
) -> Result<Return, Exception> {
	stop_call(c.host, player(c)?, call)?;
	nothing()
}

/// `getCharacterActions()`: the character's stack of engine actions.
fn character_actions(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	Ok(stack_list(c.host, player(c)?))
}
