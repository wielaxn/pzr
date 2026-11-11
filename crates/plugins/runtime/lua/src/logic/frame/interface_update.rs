use pz_lua::{Lua, LuaError};
use pz_lua_classes::support::client::ClientState;
use pz_lua_classes::support::client::lua_callbacks::LuaElementCallbacks;
use pz_ui::ParentedRoot;

use super::input_step::route_pointer;
use crate::logic::host::{EventError, EventRegistry};

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// What the interface update gave: whether it was a tick frame, the root that ended it, and the listeners that failed in the pointer events.
pub struct UpdateResult {
	pub ticked: bool,
	pub parented_root: Option<ParentedRoot>,
	pub event_errors: Vec<EventError>,
}

/// The interface update of one frame at the time `now_ms` (spec/ui/element-tree.md T19 steps 1, 2, 4, 5, 6 and 7): the waiting root list
/// changes, the tick gate, the reorder, the pointer routing (the buttons, the wheel and the movement of `spec/ui/input.md`) and the elements'
/// updates, and the fade counters (step 2). The blink counters (step 3), the tooltip (8) and the zoom keys (9) belong to the widget steps.
pub fn update_interface(
	lua: &Lua,
	client: &ClientState,
	events: &EventRegistry,
	now_ms: f64,
) -> Result<UpdateResult, LuaError> {
	client.overlays.borrow_mut().tick();
	let mut clock = client.frame_clock.get();
	let callbacks = LuaElementCallbacks::new(client, lua);
	let begun = pz_ui::begin_update(&client.tree, &mut clock, now_ms);
	client.frame_clock.set(clock);
	if let Err(parented) = begun {
		return Ok(UpdateResult {
			ticked: false,
			parented_root: Some(parented),
			event_errors: Vec::new(),
		});
	}
	let event_errors = route_pointer(lua, client, events)?;
	pz_ui::update_roots(&client.tree, clock.tick, &callbacks);
	Ok(UpdateResult {
		ticked: clock.tick,
		parented_root: None,
		event_errors,
	})
}

/// Notes the time of the frame before anything else runs: the clock `getTimestampMs` answers and the time since the previous frame.
pub fn begin_frame(
	client: &ClientState,
	now_ms: f64,
) {
	client.now_ms.set(now_ms);
	if let Some(last) = client.last_update_ms.get() {
		client.frame_seconds.set(Some(((now_ms - last) / MILLISECONDS_PER_SECOND).max(0.0)));
	}
	client.last_update_ms.set(Some(now_ms));
}
