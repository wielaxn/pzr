use pz_lua::{Lua, LuaError, Value};
use pz_lua_classes::support::client::ClientState;

use super::display_size::follow_display;
use super::fire::fire;
use super::frame_report::FrameReport;
use super::input_step::{fire_key_events, process_text_queue, sample_devices};
use super::interface_render::render_interface;
use super::interface_update::{begin_frame, update_interface};
use crate::logic::host::EventRegistry;

/// The event the main menu fires once per update (spec/ui/boot-and-flow.md B6); its one argument is always 0.
const EVENT_FRONT_END_TICK: &str = "OnFETick";
/// The event after the whole frame is built, when the Lua switched render events on (B23).
const EVENT_RENDER_TICK: &str = "OnRenderTick";

/// One frame of the main menu at the time `now_ms`: the devices are sampled and the key events fired (spec/ui/input.md I1), the interface
/// update with its pointer routing, the menu's own update (`OnFETick(0)`), then the interface frame, the text box's queue of keys, and
/// `OnRenderTick` when render events are on (spec/ui/boot-and-flow.md B6, B7 steps 4, 7 and 10; measured order in a frame: `OnFETick`,
/// `OnPreUIDraw`, `OnPostUIDraw`, `OnRenderTick`).
pub fn run_menu_frame(
	lua: &Lua,
	client: &ClientState,
	events: &EventRegistry,
	now_ms: f64,
) -> Result<FrameReport, LuaError> {
	let mut report = FrameReport::default();
	begin_frame(client, now_ms);
	sample_devices(client);
	report.event_errors.extend(follow_display(client, events)?);
	report.event_errors.extend(fire_key_events(lua, client, events)?);
	let updated = update_interface(lua, client, events, now_ms)?;
	report.ticked = updated.ticked;
	report.parented_root = updated.parented_root;
	report.event_errors.extend(updated.event_errors);
	report.event_errors.extend(fire(client, events, EVENT_FRONT_END_TICK, &[Value::Number(0.0)])?);
	report.event_errors.extend(render_interface(lua, client, events)?);
	report.event_errors.extend(process_text_queue(lua, client, events)?);
	if client.render_event.get() {
		report.event_errors.extend(fire(client, events, EVENT_RENDER_TICK, &[])?);
	}
	Ok(report)
}
