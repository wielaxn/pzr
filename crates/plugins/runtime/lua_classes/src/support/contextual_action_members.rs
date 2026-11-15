//! `triggerContextualAction`: what the interact key and the shipped menus start goes through one hook (spec: sim/world-interaction.md WI3).

use pz_lua::{Exception, ParamType, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::player;
use crate::support::character_events::{fire_event, object_value};
use crate::support::params::{nothing, TEXT};
use crate::support::target::Target;
use crate::support::timed_actions::stack::actions_of;

/// The hook the shipped Lua adds its handlers to (`Hook.ContextualAction.Add`).
const HOOK: &str = "Hook.ContextualAction";

/// WI3: the actions that run even while the character is doing a cancellable action; every other contextual action is dropped then.
const ALLOWED_WHILE_ACTING: [&str; 9] = [
	"OpenDoor",
	"CloseDoor",
	"ClimbThroughWindow",
	"ClimbOverFence",
	"OpenHutch",
	"CloseCurtain",
	"OpenCurtain",
	"CloseWindow",
	"OpenWindow",
];

/// The most parameters a contextual action takes after its name (a square, a direction, an object: `ClimbLadder`).
const MOST_PARAMETERS: usize = 3;

/// Adds `triggerContextualAction` and `isDoingActionThatCanBeCancelled` to a character class.
pub fn contextual_action_members(b: ClassBuilder) -> ClassBuilder {
	let b = (0..=MOST_PARAMETERS).fold(b, |b, extra| {
		let mut params = vec![TEXT];
		params.extend(std::iter::repeat_n(ParamType::Object, extra));
		b.method("triggerContextualAction", &params, "void", trigger_contextual_action)
	});
	b.method("isDoingActionThatCanBeCancelled", &[], "boolean", |c| {
		Ok(Return::Bool(is_doing_cancellable_action(c)?))
	})
}

/// WI3: whether the character runs a timed action. (A state that says its action can be cancelled counts too in the original; the states are not in
/// this crate's reach, so only the action queue is asked.)
// pzr:dev D517 a character counts as doing a cancellable action while its action queue is not empty; the states that say so in the original are not asked
fn is_doing_cancellable_action(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	Ok(!actions_of(c.host, player(c)?)?.is_empty())
}

/// WI3: a contextual action is dropped while the character does a cancellable action, unless its name is on the allowed list.
fn is_dropped(
	name: &str,
	acting: bool,
) -> bool {
	acting && !ALLOWED_WHILE_ACTING.contains(&name)
}

/// WI3: dropped while an action runs unless the name is allowed; else `Hook.ContextualAction(name, player, parameters...)`.
fn trigger_contextual_action(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let name = c.text(0)?.to_owned();
	if is_dropped(&name, is_doing_cancellable_action(c)?) {
		return nothing();
	}
	let mut arguments = vec![Value::text(&name), object_value(c, Target::Player(player(c)?))?];
	arguments.extend((1..c.call().args.len()).map(|at| c.value_arg(at).unwrap_or(Value::Nil)));
	fire_event(c, HOOK, arguments)?;
	nothing()
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec: WI3: the nine names run while an action runs; ladders, ropes, resting, hooks and animals do not.
	#[test]
	fn only_the_allowed_names_run_while_an_action_runs() {
		for name in ALLOWED_WHILE_ACTING {
			assert!(!is_dropped(name, true), "{name}");
		}
		for name in
			["ClimbLadder", "ClimbSheetRope", "SleepInBed", "OpenButcherHook", "AnimalsInteraction"]
		{
			assert!(is_dropped(name, true), "{name}");
			assert!(!is_dropped(name, false), "{name}");
		}
	}
}
