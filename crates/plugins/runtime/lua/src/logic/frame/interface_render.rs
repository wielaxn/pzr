use pz_lua::{Lua, LuaError};
use pz_lua_classes::support::client::ClientState;
use pz_lua_classes::support::client::lua_callbacks::LuaElementCallbacks;

use super::fire::fire;
use super::overlays::{draw_fades, draw_paused_label, draw_software_cursor};
use crate::logic::host::{EventError, EventRegistry};

/// The event before the root elements are drawn (spec/ui/render-stage.md G7).
const EVENT_PRE_UI_DRAW: &str = "OnPreUIDraw";
/// The event after the root elements, the tooltip and the paused label are drawn (G7).
const EVENT_POST_UI_DRAW: &str = "OnPostUIDraw";

/// The interface frame (spec/ui/render-stage.md G7, spec/ui/element-tree.md T22): the draw list of the last frame is thrown away and the clip
/// nesting is reset, the transition clock advances, `OnPreUIDraw` fires, the fades that come before the interface are drawn, each root element
/// draws in list order (its `prerender`, its children, its `render`), then the paused label, the fades that come after, and `OnPostUIDraw`
/// fires. The finished draw list is kept for the painter (`finished_frame`).
///
/// The tooltip object's second render (item 4) draws nothing yet: no tooltip object exists in the client (the root list renders the one the Lua
/// made).
pub fn render_interface(
	lua: &Lua,
	client: &ClientState,
	events: &EventRegistry,
) -> Result<Vec<EventError>, LuaError> {
	client.frame.borrow_mut().items.clear();
	client.clip_level.set(0);
	client.clip_suspended.set(false);
	advance_transition_clock(client);
	let mut errors = fire(client, events, EVENT_PRE_UI_DRAW, &[])?;
	draw_fades(client, true);
	let callbacks = LuaElementCallbacks::new(client, lua);
	pz_ui::render_roots(&client.tree, false, &callbacks);
	// pzr:dev D182 no second render of a tooltip object after the roots: the client has no such object yet
	draw_paused_label(client);
	draw_fades(client, false);
	errors.extend(fire(client, events, EVENT_POST_UI_DRAW, &[])?);
	draw_software_cursor(client);
	let finished = client.frame.borrow_mut().take();
	*client.finished_frame.borrow_mut() = finished;
	Ok(errors)
}

/// The clock the hover fades read: the time now and the time since the manager's last render, in milliseconds.
fn advance_transition_clock(client: &ClientState) {
	let now = client.now_ms.get();
	let (last, _) = client.ui_clock.get();
	client.ui_clock.set((now, (now - last).max(0.0)));
}
