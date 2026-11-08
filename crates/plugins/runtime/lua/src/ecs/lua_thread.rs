//! Where the Lua VM lives while the scheduler runs.
//!
//! A Lua VM is not `Send`: it belongs to the thread that made it. Resources must be `Send + Sync`, so the VM cannot be one. The event
//! registry of the booted VM is held here, per thread, by the host that owns the simulation thread; the delivery steps are exclusive
//! systems, which the scheduler runs on the calling thread on every executor, so they find it. Lua never runs inside a parallel wave.

use std::cell::RefCell;

use pz_lua::Value;

use crate::logic::host::{EventError, EventRegistry};
use crate::types::lua_event::{EventArgument, LuaEvent};

thread_local! {
	static REGISTRY: RefCell<Option<EventRegistry>> = const { RefCell::new(None) };
}

/// Makes `registry` the one the delivery steps of this thread call.
pub fn install_registry(registry: EventRegistry) {
	REGISTRY.with(|slot| *slot.borrow_mut() = Some(registry));
}

/// Forgets the registry of this thread (the delivery steps then report a missing host).
pub fn clear_registry() {
	REGISTRY.with(|slot| *slot.borrow_mut() = None);
}

/// Why an event did not reach its handlers.
#[derive(Debug, PartialEq, Eq)]
pub enum DeliveryFailure {
	/// No registry was installed on this thread.
	NoHost,
	/// The VM raised an error outside every handler.
	Vm(String),
}

/// Runs the handlers of `event` on this thread's registry. Handler errors come back; the other handlers still ran.
pub fn deliver(event: &LuaEvent) -> Result<Vec<EventError>, DeliveryFailure> {
	let arguments: Vec<Value> = event.arguments.iter().map(lua_value).collect();
	REGISTRY.with(|slot| {
		let registry = slot.borrow().clone().ok_or(DeliveryFailure::NoHost)?;
		registry
			.trigger(&event.name, &arguments)
			.map_err(|error| DeliveryFailure::Vm(error.message().to_string()))
	})
}

fn lua_value(argument: &EventArgument) -> Value {
	match argument {
		EventArgument::Nil => Value::Nil,
		EventArgument::Bool(flag) => Value::Bool(*flag),
		EventArgument::Number(number) => Value::Number(*number),
		EventArgument::Text(text) => Value::text(text),
	}
}
