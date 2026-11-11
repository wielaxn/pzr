use pz_lua::{LuaError, Value};
use pz_lua_classes::support::client::ClientState;

use crate::logic::host::{EventError, EventRegistry};

/// Fires an event and notes in the client's not-yet log which event was running; the listeners' errors come back.
pub(super) fn fire(
	client: &ClientState,
	events: &EventRegistry,
	name: &str,
	arguments: &[Value],
) -> Result<Vec<EventError>, LuaError> {
	client.not_yet.set_context(name);
	events.trigger(name, arguments)
}
