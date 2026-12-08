//! Calling the Lua object of an action (spec timed-actions TA2): each callback is looked up by name on the table and its classes, called with the
//! table as its only argument in a protected call, and an error is logged and counts as the call having returned nothing.

use pz_actors::ActionId;
use pz_lua::Value;

use crate::support::host::Host;

/// The Lua object has no function of that name, or the action no longer has a Lua object: a call that returned nothing.
fn call(
	host: &Host,
	id: ActionId,
	name: &str,
	extra_arguments: &[Value],
) -> Option<Value> {
	let table = host.timed_actions().table(id)?;
	let Ok(Value::Function(function)) = table.get_str(name) else {
		return None;
	};
	let mut arguments = vec![Value::Table(table)];
	arguments.extend_from_slice(extra_arguments);
	match function.call(&arguments) {
		Ok(results) => results.into_iter().next(),
		Err(error) => {
			let message = format!("timed action callback {name} failed: {}", error.message());
			host.client().console.borrow_mut().push(message);
			None
		}
	}
}

/// A callback whose result is ignored: `start`, `update`, `stop`, `perform`, `complete`, `interruptWaitToStart`.
pub fn notify(
	host: &Host,
	id: ActionId,
	name: &str,
) {
	call(host, id, name, &[]);
}

/// `animEvent(event, parameter)`: an animation event handed to the action; an action with no such function ignores it (spec timed-actions TA13).
pub fn notify_event(
	host: &Host,
	id: ActionId,
	event: &str,
	parameter: &str,
) {
	call(host, id, "animEvent", &[Value::text(event), Value::text(parameter)]);
}

/// `isValid` counts as true only when it returned the boolean true: nothing, a number or any other truthy value means not valid.
pub fn is_valid(
	host: &Host,
	id: ActionId,
) -> bool {
	matches!(call(host, id, "isValid", &[]), Some(Value::Bool(true)))
}

/// `waitToStart` lets the action start only when it returned exactly the boolean false: nothing or true means "keep waiting".
pub fn lets_start(
	host: &Host,
	id: ActionId,
) -> bool {
	matches!(call(host, id, "waitToStart", &[]), Some(Value::Bool(false)))
}
