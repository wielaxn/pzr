//! The Lua class `org.lwjglx.input.Keyboard`: the key code constants (`Keyboard.KEY_J`) and the key name table (spec/ui/input.md, "Key code table",
//! I32).

use std::rc::Rc;

use pz_lua::{ClassDef, Constant, Return};
use pz_ui::KEYBOARD_SIZE;

use crate::support::client::key_names::{key_code_of_name, keyboard_constants, keyboard_key_name};
use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "org.lwjglx.input.Keyboard";
const CLASS_NAME: &str = "Keyboard";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let mut class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constant("KEYBOARD_SIZE", Constant::Number(KEYBOARD_SIZE as f64))
		.constant("CHAR_NONE", Constant::Number(0.0));
	for (name, code) in keyboard_constants() {
		class = class.constant(&name, Constant::Number(f64::from(code)));
	}
	class
		.static_fn("getKeyName", &[INT], "String", |c| {
			Ok(keyboard_key_name(c.int(0) as i32).map_or(Return::Null, Return::Text))
		})
		.static_fn("getKeyIndex", &[TEXT], "int", |c| {
			Ok(Return::Int(i64::from(key_code_of_name(c.text(0).unwrap_or_default()))))
		})
		.static_fn("initKeyNames", &[], "void", |_| nothing())
		.static_fn("isKeyDown", &[INT], "boolean", |c| {
			Ok(Return::Bool(c.state.input.keyboard.borrow().is_down_raw(c.int(0) as u16)))
		})
		.build()
}
