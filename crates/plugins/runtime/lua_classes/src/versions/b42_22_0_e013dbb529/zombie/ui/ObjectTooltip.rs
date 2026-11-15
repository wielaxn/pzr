//! The Lua class `zombie.ui.ObjectTooltip`: the helper the shipped item tooltip makes to measure and draw an item's rows (spec/ui/windows-and-widgets.md W4,
//! spec/ui/widgets-java.md V2). It is an element that is never added to the root list. It keeps the flags the Lua sets; the rows an item writes are the
//! item's `DoTooltip` (`support/item_tooltip_members.rs`). The `Layout` helpers (`beginLayout`) are not built.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};
use pz_ui::ElementId;

use crate::support::client::element_members::{new_element, with_element_members};
use crate::support::client::item_tooltip::{tooltip_font, tooltip_padding};
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::tooltip_state::TooltipState;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, INT, TEXT};

pub const LONG_NAME: &str = "zombie.ui.ObjectTooltip";
pub const CLASS_NAME: &str = "ObjectTooltip";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&[], |c| Ok(new_element(c, CLASS_NAME)))
	.method("setMeasureOnly", &[BOOLEAN], "void", |c| {
		change(c, |held| held.measure_only = c.bool(0))
	})
	.method("isMeasureOnly", &[], "boolean", |c| {
		Ok(Return::Bool(read(c, |held| held.measure_only)))
	})
	.method("setWeightOfStack", &[FLOAT], "void", |c| {
		change(c, |held| held.weight_of_stack = c.float32(0))
	})
	.method("getWeightOfStack", &[], "float", |c| {
		Ok(Return::Float(read(c, |held| held.weight_of_stack)))
	})
	.method("setCharacter", &[ParamType::Object], "void", |c| {
		change(c, |held| held.character = c.value(0))
	})
	.method("getCharacter", &[], "IsoGameCharacter", |c| {
		Ok(read(c, |held| held.character.clone()).map_or(Return::Null, Return::Value))
	})
	.method("getLineSpacing", &[], "int", |c| {
		Ok(Return::Int(tooltip_font(c.state).map_or(0, |font| i64::from(font.font.line_height()))))
	})
	.method("checkFont", &[], "void", |_| nothing())
	.method("adjustWidth", &[INT, TEXT], "void", |c| {
		let wanted = c.int(0) as i32
			+ tooltip_font(c.state).map_or(0, |font| {
				pz_ui::logic::draw::text_measure::measure_width(
					&font,
					c.text(1).unwrap_or_default(),
				)
			})
			+ tooltip_padding(c.state).map_or(0, |pad| pad.0);
		grow_width(c, wanted)
	})
	.method("show", &[], "void", |_| nothing())
	.method("hide", &[], "void", |_| nothing())
	.build()
}

fn element(c: &Cx<'_, '_, ClientState>) -> Result<ElementId, pz_lua::Exception> {
	Ok(ElementId(c.this_raw()? as u32))
}

fn change(
	c: &Cx<'_, '_, ClientState>,
	apply: impl FnOnce(&mut TooltipState),
) -> Result<Return, pz_lua::Exception> {
	let id = element(c)?;
	apply(c.state.tooltips.borrow_mut().entry(id).or_default());
	nothing()
}

fn read<R: Default>(
	c: &Cx<'_, '_, ClientState>,
	get: impl FnOnce(&TooltipState) -> R,
) -> R {
	let Ok(id) = element(c) else {
		return R::default();
	};
	c.state.tooltips.borrow().get(&id).map(get).unwrap_or_default()
}

/// The tooltip's width grows to `wanted` and never shrinks (W4).
fn grow_width(
	c: &Cx<'_, '_, ClientState>,
	wanted: i32,
) -> Result<Return, pz_lua::Exception> {
	let id = element(c)?;
	if let Some(held) = c.state.tree.borrow_mut().get_mut(id) {
		held.width = held.width.max(wanted as f32);
	}
	nothing()
}
