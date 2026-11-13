//! A boundary step: the events Rust posted since the last step go to the Lua handlers.

use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::lua_thread::deliver;
use crate::ecs::resources::lua_events::{LuaEventErrors, LuaEvents};

// pzr:dev D020 events posted by Rust reach Lua handlers at the next tick boundary, in order, not in line with the code that posted them
/// Hands every posted event to its handlers, oldest first, and records what went wrong. An exclusive system: Lua handlers may touch
/// anything, so nothing runs beside it, and it runs on the thread that owns the VM.
pub fn deliver_lua_events(
	_world: &mut World,
	resources: &Resources,
) {
	let events = match resources.write::<LuaEvents>() {
		Some(mut mailbox) => mailbox.take(),
		None => return,
	};
	let Some(mut errors) = resources.write::<LuaEventErrors>() else {
		return;
	};
	for event in &events {
		errors.record_firing(&event.name, deliver(event));
	}
}
