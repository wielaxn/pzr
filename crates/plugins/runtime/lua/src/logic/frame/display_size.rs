//! The size of the display: the window's drawing area follows the window, and the core's screen size follows it at the start of each frame (spec/ui/scaling.md S1, S2).

use pz_lua::{LuaError, Value};
use pz_lua_classes::support::client::ClientState;

use super::fire::fire;
use crate::logic::host::{EventError, EventRegistry};

/// The event of a changed screen size: old width and height, then new width and height (spec/ui/events.md).
const EVENT_RESOLUTION_CHANGE: &str = "OnResolutionChange";

/// When the display has another size than the core's screen, the screen takes the display's size, the change is logged and `OnResolutionChange` is fired once with the old and the
/// new size (S2). The Lua lays its screens out again in its listeners; the engine moves no element of a root. A display of no size (a minimised window) changes nothing.
pub(crate) fn follow_display(
	client: &ClientState,
	events: &EventRegistry,
) -> Result<Vec<EventError>, LuaError> {
	let Some(new) = client.display_size.get().filter(|(width, height)| *width > 0 && *height > 0)
	else {
		return Ok(Vec::new());
	};
	let old = client.screen.get();
	if new == old {
		return Ok(Vec::new());
	}
	client.screen.set(new);
	let full_screen = client.options.borrow().flag("fullScreen");
	client.log_line(format!(
		"Screen resolution changed from {}x{} to {}x{} fullScreen={full_screen}",
		old.0, old.1, new.0, new.1
	));
	let number = |size: u32| Value::Number(f64::from(size));
	fire(
		client,
		events,
		EVENT_RESOLUTION_CHANGE,
		&[number(old.0), number(old.1), number(new.0), number(new.1)],
	)
}
