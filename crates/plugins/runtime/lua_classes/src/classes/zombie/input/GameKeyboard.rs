//! The Lua class `zombie.input.GameKeyboard`: the keyboard as the frame sampled it, by key code or by the name of a binding (spec/ui/input.md
//! I18, I19, I22, I29).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::classes::globals::input_globals::binding_name;
use crate::support::client::key_queries::Moment;
use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT, TEXT, class};

pub const LONG_NAME: &str = "zombie.input.GameKeyboard";
const CLASS_NAME: &str = "GameKeyboard";
const KEYBIND_CLASS: &str = "KeybindId";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// One of the three state queries, by code, by binding name and by `KeybindId`.
fn state_query(
	def: StateClass<ClientState>,
	name: &'static str,
	moment: Moment,
) -> StateClass<ClientState> {
	def.static_fn(name, &[INT], "boolean", move |c| {
		Ok(Return::Bool(c.state.key_state(c.int(0) as i32, moment)))
	})
	.static_fn(name, &[TEXT], "boolean", move |c| {
		Ok(Return::Bool(c.state.binding_state(c.text(0).unwrap_or_default(), moment)))
	})
	.static_fn(name, &[class(KEYBIND_CLASS)], "boolean", move |c| {
		let bound = binding_name(c, 0)?;
		Ok(Return::Bool(c.state.binding_state(&bound, moment)))
	})
}

/// One of the `whichKey...` queries: the code of the binding's key in that state, 0 for none; `skip_mouse` ignores the mouse codes.
fn which_key(
	def: StateClass<ClientState>,
	name: &'static str,
	moment: Moment,
	skip_mouse: bool,
) -> StateClass<ClientState> {
	let find = move |state: &ClientState, bound: &str| -> i64 {
		let binding = state.input.bindings.borrow().binding(bound);
		let code = state.binding_key_in_state(&binding, moment).unwrap_or(0);
		if skip_mouse && code >= i32::from(pz_ui::MOUSE_KEY_BASE) {
			0
		} else {
			i64::from(code)
		}
	};
	def.static_fn(name, &[TEXT], "int", move |c| {
		Ok(Return::Int(find(c.state, c.text(0).unwrap_or_default())))
	})
	.static_fn(name, &[class(KEYBIND_CLASS)], "int", move |c| {
		let bound = binding_name(c, 0)?;
		Ok(Return::Int(find(c.state, &bound)))
	})
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let def = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME);
	let def = state_query(def, "isKeyDown", Moment::Now);
	let def = state_query(def, "wasKeyDown", Moment::Before);
	let def = state_query(def, "isKeyPressed", Moment::Pressed);
	let def = which_key(def, "whichKeyDown", Moment::Now, false);
	let def = which_key(def, "whichKeyDownIgnoreMouse", Moment::Now, true);
	let def = which_key(def, "whichKeyPressed", Moment::Pressed, false);
	let def = which_key(def, "whichKeyWasDown", Moment::Before, false);
	def.static_fn("isKeyDownRaw", &[INT], "boolean", |c| {
		Ok(Return::Bool(c.state.input.keyboard.borrow().is_down_raw(c.int(0) as u16)))
	})
	.static_fn("wasKeyDownRaw", &[INT], "boolean", |c| {
		Ok(Return::Bool(c.state.input.keyboard.borrow().was_down_raw(c.int(0) as u16)))
	})
	.static_fn("eatKeyPress", &[INT], "void", |c| {
		c.state.input.keyboard.borrow_mut().eat(c.int(0) as u16);
		nothing()
	})
	.static_fn("setDoLuaKeyPressed", &[BOOLEAN], "void", |c| {
		c.state.input.keyboard.borrow_mut().lua_key_events = c.bool(0);
		nothing()
	})
	.build()
}
