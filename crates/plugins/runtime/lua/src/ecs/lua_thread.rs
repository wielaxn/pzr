//! Where the Lua VM lives while the scheduler runs.
//!
//! A Lua VM is not `Send`: it belongs to the thread that made it. Resources must be `Send + Sync`, so the VM cannot be one. The event
//! registry of the booted VM is held here, per thread, by the host that owns the simulation thread; the delivery steps are exclusive
//! systems, which the scheduler runs on the calling thread on every executor, so they find it. Lua never runs inside a parallel wave.

use std::cell::RefCell;
use std::rc::Rc;

use pz_entities::Resources;
use pz_entities::hecs::World;
use pz_lua::Value;

use crate::ecs::resources::lua_events::LuaEventErrors;

use crate::logic::host::{EventError, EventRegistry};
use crate::types::game_link::LinkParts;
use crate::types::lua_event::{EventArgument, LuaEvent};

thread_local! {
	static REGISTRY: RefCell<Option<EventRegistry>> = const { RefCell::new(None) };
	static LINK: RefCell<Option<Rc<LinkParts>>> = const { RefCell::new(None) };
}

/// Makes `link` the game's hold on the host that the stages of this thread use: the objects the events carry and what they tell the Lua.
pub fn install_link(link: Rc<LinkParts>) {
	LINK.with(|slot| *slot.borrow_mut() = Some(link));
}

/// Forgets the link of this thread (a game that is left).
pub fn clear_link() {
	LINK.with(|slot| *slot.borrow_mut() = None);
}

/// Runs `use_link` with the link of this thread's game, when a game runs.
pub fn with_link<T>(use_link: impl FnOnce(&LinkParts) -> T) -> Option<T> {
	let link = LINK.with(|slot| slot.borrow().clone())?;
	Some(use_link(&link))
}

/// Makes `registry` the one the delivery steps of this thread call.
pub fn install_registry(registry: EventRegistry) {
	REGISTRY.with(|slot| *slot.borrow_mut() = Some(registry));
}

/// Forgets the registry of this thread (the delivery steps then report a missing host).
pub fn clear_registry() {
	REGISTRY.with(|slot| *slot.borrow_mut() = None);
}

/// Forgets the registry of this thread only when it is `registry`: a host that is dropped after its successor was made must not take the successor's away.
pub fn clear_registry_of(registry: &EventRegistry) {
	REGISTRY.with(|slot| {
		let mut slot = slot.borrow_mut();
		if slot.as_ref().is_some_and(|installed| installed.is_same_as(registry)) {
			*slot = None;
		}
	});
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
	trigger(&event.name, &arguments)
}

/// Runs the handlers of the event `name` with Lua values as arguments (an object is one) on this thread's registry.
pub fn trigger(
	name: &str,
	arguments: &[Value],
) -> Result<Vec<EventError>, DeliveryFailure> {
	REGISTRY.with(|slot| {
		let registry = slot.borrow().clone().ok_or(DeliveryFailure::NoHost)?;
		registry
			.trigger(name, arguments)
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

/// Fires the event `name` with `arguments` at once, in line with the system that fires it; what went wrong is kept in the [`LuaEventErrors`] of the app. The
/// game's world is lent to the Lua for the call: the handlers read and change the entities and items the update is working on.
pub fn fire_now(
	world: &mut World,
	resources: &Resources,
	name: &str,
	arguments: &[Value],
) {
	let result = lend_world(world, resources, || trigger(name, arguments));
	if let Some(mut errors) = resources.write::<LuaEventErrors>() {
		errors.record_firing(name, result);
	}
}

// pzr:dev D309 the game's one world rests in the Lua's host between updates and is lent to it inside an update's events by an exchange of the entity and item stores
/// Runs `call` with the game's entities and items in the Lua's host and gives them back after. Outside a game there is nothing to lend.
pub fn lend_world<R>(
	world: &mut World,
	resources: &Resources,
	call: impl FnOnce() -> R,
) -> R {
	let lent = with_link(|link| link.exchange_world(world, resources)).unwrap_or(false);
	let answer = call();
	if lent {
		with_link(|link| link.exchange_world(world, resources));
	}
	answer
}

/// The event a paused frame fires and nothing else (spec/ui/boot-and-flow.md B7): `OnTickEvenPaused(0)`.
const EVENT_TICK_EVEN_PAUSED: &str = "OnTickEvenPaused";

/// Fires the update event of a paused frame, with the argument 0.
pub fn fire_paused_tick(
	world: &mut World,
	resources: &Resources,
) {
	fire_now(world, resources, EVENT_TICK_EVEN_PAUSED, &[Value::Number(0.0)]);
}
