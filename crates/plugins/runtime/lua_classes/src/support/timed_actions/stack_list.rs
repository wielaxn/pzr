//! The list `getCharacterActions()` answers: a stack object that reads the character's stack of engine actions whenever it is used.

use std::rc::Rc;

use pz_actors::ActionId;
use pz_entities::hecs::Entity;
use pz_lua::{HandleBits, Lua, Return, Value};

use super::stack::actions_of;
use crate::support::host::Host;
use crate::support::target::Target;

/// The class of the stock's stack object the list is made as.
const STACK_CLASS: &str = "Stack";
const ACTION_CLASS: &str = "LuaTimedActionNew";

/// The list of the character's actions, the same object at every call (the queue asks for it at every tick). A script that keeps it reads the stack
/// as it is later.
pub fn stack_list(
	host: &Host,
	character: Entity,
) -> Return {
	if let Some(bits) = host.timed_actions().stack_list_of(character) {
		return list_object(bits);
	}
	let weak = host.handle();
	let source = Rc::new(move |lua: &Lua| match weak.upgrade() {
		Some(host) => action_values(&host, lua, character),
		None => Vec::new(),
	});
	let made = host.client().lists.make_live(STACK_CLASS, Vec::new(), source);
	if let Return::Object {
		bits,
		..
	} = &made
	{
		host.timed_actions_mut().set_stack_list(character, *bits);
	}
	made
}

fn list_object(bits: HandleBits) -> Return {
	Return::Object {
		bits,
		class: STACK_CLASS.to_owned(),
	}
}

/// The Lua objects of the actions on the character's stack now.
fn action_values(
	host: &Host,
	lua: &Lua,
	character: Entity,
) -> Vec<Value> {
	let actions: Vec<ActionId> = actions_of(host, character).unwrap_or_default();
	actions
		.into_iter()
		.filter_map(|id| lua.make_object(host.bits_of(Target::TimedAction(id)), ACTION_CLASS).ok())
		.collect()
}
