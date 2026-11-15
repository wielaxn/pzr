//! The global functions of the mouse, the keyboard and the screen split between players (spec/ui/input.md I2, I18, I22, I31, I32).

use std::rc::Rc;

use pz_lua::{Exception, MethodDef, Return};
use pz_ui::logic::draw::player_viewport::player_rectangle;
use pz_ui::logic::input::key_codes::{ALT_KEYS, CONTROL_KEYS, SHIFT_KEYS};

use crate::support::client::key_names::{
	key_code_of_name, keyboard_key_name, translation_key_of_code,
};
use crate::support::client::key_queries::Moment;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT, TEXT, class};

/// The class name of a binding id (`KeybindId.MELEE`).
const KEYBIND_CLASS: &str = "KeybindId";

pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	functions_over(host.client())
}

pub fn functions_over(client: &SharedClient) -> Vec<MethodDef> {
	let class = StateClass::<ClientState>::new(client, "InputGlobals", "InputGlobals")
		.static_fn("getMouseX", &[], "int", |c| Ok(Return::Int(pointer(c).0 as i64)))
		.static_fn("getMouseY", &[], "int", |c| Ok(Return::Int(pointer(c).1 as i64)))
		.static_fn("getMouseXScaled", &[], "int", |c| Ok(Return::Int(pointer(c).0 as i64)))
		.static_fn("getMouseYScaled", &[], "int", |c| Ok(Return::Int(pointer(c).1 as i64)))
		.static_fn("setMouseXY", &[INT, INT], "void", |c| {
			place_pointer(c.state, c.int(0) as f32, c.int(1) as f32);
			nothing()
		})
		.static_fn("isMouseButtonDown", &[INT], "boolean", |c| {
			Ok(Return::Bool(c.state.mouse().is_down(c.int(0).max(0) as usize)))
		})
		.static_fn("isMouseButtonPressed", &[INT], "boolean", |c| {
			Ok(Return::Bool(c.state.mouse().is_pressed(c.int(0).max(0) as usize)))
		})
		.static_fn("isShiftKeyDown", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.modifier_down(SHIFT_KEYS)))
		})
		.static_fn("isCtrlKeyDown", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.modifier_down(CONTROL_KEYS)))
		})
		.static_fn("isAltKeyDown", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.modifier_down(ALT_KEYS)))
		})
		.static_fn("isMetaKeyDown", &[], "boolean", |c| Ok(Return::Bool(c.state.meta_down())))
		.static_fn("doKeyPress", &[BOOLEAN], "void", |c| {
			c.state.input.keyboard.borrow_mut().lua_key_events = c.bool(0);
			nothing()
		})
		.static_fn("getKeyName", &[INT], "String", |c| Ok(key_name(c)))
		.static_fn("getKeyCode", &[TEXT], "int", |c| {
			Ok(Return::Int(i64::from(key_code_of_name(c.text(0).unwrap_or_default()))))
		})
		.static_fn("getNumActivePlayers", &[], "int", |c| {
			Ok(Return::Int(c.state.input.active_players.get() as i64))
		});
	let class = player_screen_functions(class);
	let class = key_query(class, "isKeyDown", Moment::Now);
	let class = key_query(class, "wasKeyDown", Moment::Before);
	let class = key_query(class, "isKeyPressed", Moment::Pressed);
	class.build().statics
}

fn pointer(c: &Cx<'_, '_, ClientState>) -> (f32, f32) {
	c.state.pointer.get()
}

/// The Lua moved the pointer: the host's pointer, the sampled one and the one the elements read all go there.
pub fn place_pointer(
	state: &ClientState,
	x: f32,
	y: f32,
) {
	state.input.host.borrow_mut().move_pointer(x, y);
	state.input.mouse.borrow_mut().place_pointer((x, y));
	state.pointer.set((x, y));
}

/// `getKeyName(code)`: the translated name of a key or mouse button, or its table name when the language has none (I32).
fn key_name(c: &Cx<'_, '_, ClientState>) -> Return {
	let code = c.int(0) as i32;
	let Some((key, _is_mouse)) = translation_key_of_code(code) else {
		return Return::Null;
	};
	if let Some(text) = c.state.texts.borrow().get_text_or_null(&key, &[]) {
		return Return::Text(text);
	}
	keyboard_key_name(code).map_or(Return::Null, Return::Text)
}

/// One of `isKeyDown`, `wasKeyDown` and `isKeyPressed`: by code, by the name of a binding or by a `KeybindId`.
fn key_query(
	class: StateClass<ClientState>,
	name: &'static str,
	moment: Moment,
) -> StateClass<ClientState> {
	class
		.static_fn(name, &[INT], "boolean", move |c| {
			Ok(Return::Bool(c.state.key_state(c.int(0) as i32, moment)))
		})
		.static_fn(name, &[TEXT], "boolean", move |c| {
			Ok(Return::Bool(c.state.binding_state(c.text(0).unwrap_or_default(), moment)))
		})
		.static_fn(name, &[class_param()], "boolean", move |c| {
			let name = binding_name(c, 0)?;
			Ok(Return::Bool(c.state.binding_state(&name, moment)))
		})
}

fn class_param() -> pz_lua::ParamType {
	class(KEYBIND_CLASS)
}

/// The name of the binding given as a `KeybindId` object or as text.
pub fn binding_name(
	c: &Cx<'_, '_, ClientState>,
	index: usize,
) -> Result<String, Exception> {
	if let Some(text) = c.text(index) {
		return Ok(text.to_owned());
	}
	c.constant_text(index).ok_or_else(|| Exception("the argument is not a key binding".to_string()))
}

/// `getPlayerScreenLeft`, `Top`, `Width` and `Height` of a player (I31).
fn player_screen_functions(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.static_fn("getPlayerScreenLeft", &[INT], "int", |c| Ok(Return::Int(i64::from(rect(c).x))))
		.static_fn("getPlayerScreenTop", &[INT], "int", |c| Ok(Return::Int(i64::from(rect(c).y))))
		.static_fn("getPlayerScreenWidth", &[INT], "int", |c| {
			Ok(Return::Int(i64::from(rect(c).width)))
		})
		.static_fn("getPlayerScreenHeight", &[INT], "int", |c| {
			Ok(Return::Int(i64::from(rect(c).height)))
		})
}

fn rect(c: &Cx<'_, '_, ClientState>) -> pz_ui::PixelRect {
	let player = c.int(0).clamp(0, 3) as usize;
	player_rectangle(player, c.state.input.active_players.get(), c.state.screen.get())
}
