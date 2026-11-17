//! The Lua class `zombie.ui.Clock`: the clock of the game screen, reached by `UIManager.getClock()`. The one here is an element that takes its place, size
//! and visibility like any element and draws nothing: the clock's face is the HUD step's. It starts hidden, as the stock's does (probe `B_health_debug_calls`).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::element_members::with_element_members;
use crate::support::client::state_class::{StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.ui.Clock";
pub const CLASS_NAME: &str = "Clock";
/// The clock's width and height in pixels, as the stock's clock reads them.
const CLOCK_WIDTH: f32 = 156.0;
const CLOCK_HEIGHT: f32 = 62.0;
/// The gap between the clock and the top and right edges of the window.
const CLOCK_MARGIN: f32 = 10.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The clock of the game screen as an object, made the first time it is asked for.
// pzr:dev D1235 the clock is an element that draws nothing and shows no date; it is not in the root list. The stock lists a clock at the top right (156 by 62, hidden at the start)
pub fn the_clock(state: &ClientState) -> Return {
	let existing = state.clock_panel.get();
	let id = existing.unwrap_or_else(|| {
		let id = state.tree.borrow_mut().create(CLASS_NAME, None);
		let (screen_width, _) = state.screen.get();
		if let Some(element) = state.tree.borrow_mut().get_mut(id) {
			element.width = CLOCK_WIDTH;
			element.height = CLOCK_HEIGHT;
			element.x = screen_width as f32 - CLOCK_WIDTH - CLOCK_MARGIN;
			element.y = CLOCK_MARGIN;
			element.visible = false;
		}
		state.clock_panel.set(Some(id));
		id
	});
	object(CLASS_NAME, u64::from(id.0))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.method("isDateVisible", &[], "boolean", |_| Ok(Return::Bool(false)))
	.method("resize", &[], "void", |_| nothing())
	.build()
}
