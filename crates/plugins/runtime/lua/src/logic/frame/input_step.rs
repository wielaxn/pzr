//! The input steps of a frame (spec/ui/input.md I1): the devices are sampled, the key events are fired, the pointer is routed through the
//! interface inside the interface update, and after the drawing the text box takes the queued key presses.

use pz_lua::{Lua, LuaError, Value};
use pz_lua_classes::support::client::ClientState;
use pz_lua_classes::support::client::lua_callbacks::LuaElementCallbacks;
use pz_lua_classes::support::client::text_entry;
use pz_ui::{KeyEdge, KeyTransition, Routing, UiEvent, offer_key, route_mouse};

use super::fire::fire;
use crate::logic::host::{EventError, EventRegistry};

/// The events a key's edge fires after the hooks did not consume it (spec/ui/input.md I19).
const EVENT_KEY_PRESSED: &str = "OnKeyPressed";
const EVENT_KEY_START_PRESSED: &str = "OnKeyStartPressed";
const EVENT_KEY_KEEP_PRESSED: &str = "OnKeyKeepPressed";
const EVENT_CUSTOM_KEY: &str = "OnCustomUIKey";
const EVENT_CUSTOM_KEY_PRESSED: &str = "OnCustomUIKeyPressed";
const EVENT_CUSTOM_KEY_RELEASED: &str = "OnCustomUIKeyReleased";

/// Takes the sample of this frame from the host's devices: the mouse and the keyboard states are refreshed and the text queue is kept for the
/// box that has the keyboard (I1, I2).
pub fn sample_devices(client: &ClientState) {
	let now_ms = client.now_ms.get();
	let sample = client.input.host.borrow_mut().sample();
	client.input.mouse.borrow_mut().refresh(&sample.mouse, now_ms);
	client.pointer.set(client.input.mouse.borrow().pointer());
	client.input.keyboard.borrow_mut().refresh(&sample.keys_down);
	client.input.text_queue.borrow_mut().extend(sample.text_events);
}

/// The key events of this frame: for each key that changed, the hooks of the root elements first, then the Lua events (I19, I21). Nothing fires
/// while a text box has the keyboard.
pub fn fire_key_events(
	lua: &Lua,
	client: &ClientState,
	events: &EventRegistry,
) -> Result<Vec<EventError>, LuaError> {
	let transitions = client.input.keyboard.borrow_mut().transitions();
	let mut errors = Vec::new();
	if client.text_entry_active() {
		return Ok(errors);
	}
	for transition in transitions {
		let consumed = {
			let callbacks = LuaElementCallbacks::new(client, lua);
			offer_key(&routing(client, &callbacks), transition.edge, transition.code)
		};
		if !consumed {
			errors.extend(fire_edge(client, events, transition)?);
		}
	}
	Ok(errors)
}

fn fire_edge(
	client: &ClientState,
	events: &EventRegistry,
	transition: KeyTransition,
) -> Result<Vec<EventError>, LuaError> {
	let code = [Value::Number(f64::from(transition.code))];
	let lua_events = client.input.keyboard.borrow().lua_key_events;
	let mut errors = Vec::new();
	let mut send = |name: &str, only_with_lua_events: bool| -> Result<(), LuaError> {
		if only_with_lua_events && !lua_events {
			return Ok(());
		}
		errors.extend(fire(client, events, name, &code)?);
		Ok(())
	};
	match transition.edge {
		KeyEdge::Released if !transition.eaten => {
			send(EVENT_KEY_PRESSED, true)?;
			send(EVENT_CUSTOM_KEY, false)?;
			send(EVENT_CUSTOM_KEY_RELEASED, false)?;
		}
		KeyEdge::Held => send(EVENT_KEY_KEEP_PRESSED, true)?,
		KeyEdge::Pressed if !transition.eaten => {
			send(EVENT_KEY_START_PRESSED, true)?;
			send(EVENT_CUSTOM_KEY_PRESSED, false)?;
		}
		_ => {}
	}
	Ok(errors)
}

/// The routing state of this frame: the tree, the Lua callbacks, the time and the pointer.
fn routing<'a>(
	client: &'a ClientState,
	callbacks: &'a LuaElementCallbacks<'a>,
) -> Routing<'a> {
	Routing {
		tree: &client.tree,
		callbacks,
		now_ms: client.now_ms.get(),
		pointer: client.input.mouse.borrow().pointer(),
		control_lost: false,
		modal: client.input.modal.get(),
	}
}

/// The pointer's share of the interface update (T19 step 6): the buttons, the wheel and the movement are routed through the root list, and the
/// events that follow what the interface did not take are fired (I3 to I16).
pub fn route_pointer(
	lua: &Lua,
	client: &ClientState,
	events: &EventRegistry,
) -> Result<Vec<EventError>, LuaError> {
	let fired = {
		let callbacks = LuaElementCallbacks::new(client, lua);
		let routing = routing(client, &callbacks);
		let mut mouse = client.input.mouse.borrow().clone();
		let mut let_go = || text_entry::let_go_at_press(client, lua);
		let (fired, _consumed) =
			route_mouse(&routing, &mut mouse, client.input.first_player_exists.get(), &mut let_go);
		mouse.remember_pointer();
		*client.input.mouse.borrow_mut() = mouse;
		fired
	};
	fire_ui_events(client, events, &fired)
}

fn fire_ui_events(
	client: &ClientState,
	events: &EventRegistry,
	fired: &[UiEvent],
) -> Result<Vec<EventError>, LuaError> {
	let mut errors = Vec::new();
	for event in fired {
		let arguments: Vec<Value> = event.arguments.iter().map(|n| Value::Number(*n)).collect();
		errors.extend(fire(client, events, event.name, &arguments)?);
	}
	Ok(errors)
}

/// After the drawing: the key presses and characters of the frame go to the text box that has the keyboard (I25).
pub fn process_text_queue(
	lua: &Lua,
	client: &ClientState,
	events: &EventRegistry,
) -> Result<Vec<EventError>, LuaError> {
	let effects = text_entry::process_queue(client, lua);
	let mut errors = Vec::new();
	for name in effects.events {
		errors.extend(fire(client, events, name, &[])?);
	}
	Ok(errors)
}
