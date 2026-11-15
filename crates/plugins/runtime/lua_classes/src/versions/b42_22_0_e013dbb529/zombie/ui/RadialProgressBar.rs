//! The Lua class `zombie.ui.RadialProgressBar`: a round progress picture (spec/ui/widgets-java.md V7). The value, the picture and the tint are kept
//! here; the drawing of the eight triangles is not.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return, Value};
use pz_ui::ElementId;

use crate::support::client::element_members::{new_element, with_element_members};
use crate::support::client::meter_state::RadialBarState;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::DOUBLE;

pub const LONG_NAME: &str = "zombie.ui.RadialProgressBar";
const CLASS_NAME: &str = "RadialProgressBar";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	// pzr:dev D486 the dial, the round bar and the radial menu keep their values and answer the Lua, and draw nothing: no picture of the needle, the eight triangles or the ring exists yet
	let class = with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&[ParamType::LuaTable, ParamType::Object], |c| {
		let made = new_element(c, CLASS_NAME);
		if let Return::Object {
			bits,
			..
		} = &made
		{
			let state = RadialBarState {
				texture: c.value(1),
				..RadialBarState::default()
			};
			c.state.radial_bars.borrow_mut().insert(ElementId(bits.raw as u32), state);
		}
		Ok(made)
	});
	members(class).build()
}

fn members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("setValue", &[DOUBLE], "void", |c| {
			let value = c.float32(0);
			change(c, |bar| bar.set_value(value))
		})
		.method("getValue", &[], "float", |c| Ok(Return::Float(read(c, |bar| bar.value)?)))
		.method("setTexture", &[ParamType::Object], "void", |c| {
			let texture = c.value(0);
			change(c, |bar| bar.texture = texture)
		})
		.method("getTexture", &[], "Texture", |c| {
			Ok(value_or_null(read(c, |bar| bar.texture.clone())?))
		})
		.method("setColor", &[ParamType::Object], "void", |c| {
			let colour = c.value(0);
			change(c, |bar| bar.colour = colour)
		})
}

fn value_or_null(value: Option<Value>) -> Return {
	value.map_or(Return::Null, Return::Value)
}

fn this(c: &Cx<'_, '_, ClientState>) -> Result<ElementId, Exception> {
	Ok(ElementId(c.this_raw()? as u32))
}

fn change(
	c: &Cx<'_, '_, ClientState>,
	change: impl FnOnce(&mut RadialBarState),
) -> Result<Return, Exception> {
	if let Some(bar) = c.state.radial_bars.borrow_mut().get_mut(&this(c)?) {
		change(bar);
	}
	nothing()
}

fn read<R>(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&RadialBarState) -> R,
) -> Result<R, Exception> {
	Ok(read(&c.state.radial_bars.borrow().get(&this(c)?).cloned().unwrap_or_default()))
}
