//! The Lua class `zombie.ui.UIManager`: the root list of the interface (spec/ui/element-tree.md T13, T21, T37). `AddUI` and `RemoveElement` only
//! record the request; the list changes at the next update of the frame, which applies the waiting changes first. The fades, the paused label's
//! switches and `DrawTexture` are in `support/client/overlay_members.rs`.

use std::cell::Cell;
use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_ui::ElementId;
use pz_ui::logic::input::double_click::{
	DOUBLE_CLICK_DISTANCE, DOUBLE_CLICK_INTERVAL_MS, is_double_click,
};

use crate::classes::zombie::ui::clock::the_clock;
use crate::classes::zombie::ui::moodles_ui::panel_object;
use crate::classes::zombie::ui::speed_controls::the_control;
use crate::support::client::element_lists::{elements_of_list, live_list};
use crate::support::client::inventory_panels::{InventoryPanels, PanelPair, RECORDED_PLAYER};
use crate::support::client::list_key::ListKey;
use crate::support::client::overlay_members::with_overlay_members;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::DOUBLE;

pub const LONG_NAME: &str = "zombie.ui.UIManager";
const CLASS_NAME: &str = "UIManager";
const MILLIS_PER_SECOND: f64 = 1000.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn element_arg(c: &Cx<'_, '_, ClientState>) -> Result<ElementId, Exception> {
	c.object_raw(0)
		.map(|raw| ElementId(raw as u32))
		.ok_or_else(|| Exception("the argument is not an interface element".to_string()))
}

/// `setPlayerInventory` and `setPlayerInventoryTooltip`: the pair of windows of player 0 goes into the slot `slot` names; another player's pair is not kept.
fn record_panels(
	c: &Cx<'_, '_, ClientState>,
	slot: impl Fn(&InventoryPanels) -> &Cell<Option<PanelPair>>,
) -> Result<Return, Exception> {
	if c.int(0) != RECORDED_PLAYER {
		return nothing();
	}
	let (inventory, loot) = (c.object_raw(1), c.object_raw(2));
	let pair = inventory.zip(loot).map(|(a, b)| (ElementId(a as u32), ElementId(b as u32)));
	slot(&c.state.inventory_panels).set(pair);
	nothing()
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let element = ParamType::Class("UIElement".to_string());
	let class_def = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME);
	with_overlay_members(class_def)
		.static_fn("AddUI", std::slice::from_ref(&element), "void", |c| {
			c.state.tree.borrow_mut().request_root_addition(element_arg(c)?);
			nothing()
		})
		.static_fn("RemoveElement", std::slice::from_ref(&element), "void", |c| {
			c.state.tree.borrow_mut().request_root_removal(element_arg(c)?);
			nothing()
		})
		.static_fn(
			"setPlayerInventory",
			&[ParamType::Int, element.clone(), element.clone()],
			"void",
			|c| record_panels(c, |panels| &panels.windows),
		)
		.static_fn(
			"setPlayerInventoryTooltip",
			&[ParamType::Int, element.clone(), element],
			"void",
			|c| record_panels(c, |panels| &panels.tooltips),
		)
		.static_fn("clearArrays", &[], "void", |c| {
			c.state.tree.borrow_mut().clear_roots();
			nothing()
		})
		.static_fn("getSpeedControls", &[], "SpeedControls", |c| Ok(the_control(c.state)))
		.static_fn("getClock", &[], "Clock", |c| Ok(the_clock(c.state)))
		.static_fn("getMoodleUI", &[DOUBLE], "MoodlesUI", |c| {
			Ok(panel_object(c.state, c.float(0) as i64).unwrap_or(Return::Null))
		})
		.static_fn("getUI", &[], "ArrayList", |c| Ok(live_list(c.state, ListKey::Roots)))
		.static_fn("setUI", &[ParamType::Object], "void", |c| {
			let raw =
				c.object_raw(0).ok_or_else(|| Exception("the argument is not a list".into()))?;
			let roots = elements_of_list(c.state, c.lua(), raw);
			c.state.tree.borrow_mut().set_roots(roots);
			nothing()
		})
		.static_fn("getMillisSinceLastUpdate", &[], "double", |c| {
			Ok(Return::Double(c.state.frame_clock.get().millis_since_last_update))
		})
		.static_fn("getSecondsSinceLastUpdate", &[], "double", |c| {
			Ok(Return::Double(
				c.state.frame_clock.get().millis_since_last_update / MILLIS_PER_SECOND,
			))
		})
		.static_fn("getMillisSinceLastRender", &[], "double", |c| {
			Ok(Return::Double(c.state.ui_clock.get().1))
		})
		.static_fn("getSecondsSinceLastRender", &[], "double", |c| {
			Ok(Return::Double(c.state.ui_clock.get().1 / MILLIS_PER_SECOND))
		})
		.static_fn("isModalVisible", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.tree.borrow().is_modal_visible()))
		})
		.static_fn("isForceCursorVisible", &[], "boolean", |c| {
			let (x, y) = c.state.pointer.get();
			Ok(Return::Bool(c.state.tree.borrow().is_force_cursor_visible(x, y)))
		})
		.static_fn("getLastMouseX", &[], "Double", |c| {
			Ok(Return::Double(f64::from(c.state.input.mouse.borrow().last_pointer().0)))
		})
		.static_fn("getLastMouseY", &[], "Double", |c| {
			Ok(Return::Double(f64::from(c.state.input.mouse.borrow().last_pointer().1)))
		})
		.static_fn("getDoubleClickDist", &[], "Double", |_| {
			Ok(Return::Double(f64::from(DOUBLE_CLICK_DISTANCE)))
		})
		.static_fn("getDoubleClickInterval", &[], "Double", |_| {
			Ok(Return::Double(DOUBLE_CLICK_INTERVAL_MS))
		})
		.static_fn("isDoubleClick", &[DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE], "Boolean", |c| {
			let elapsed = c.state.now_ms.get() - c.float(4);
			let point = |i: usize| c.float(i) as f32;
			Ok(Return::Bool(is_double_click(point(0), point(1), point(2), point(3), elapsed)))
		})
		.build()
}
