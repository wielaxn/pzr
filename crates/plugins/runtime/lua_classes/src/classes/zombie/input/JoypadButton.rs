//! The Lua class `zombie.input.JoypadButton`: the buttons of a controller. With no controller plugged in every button is up; the list and the
//! lookup by number are the engine's (spec/ui/joypad.md J1, J20).

use std::rc::Rc;

use pz_input::BUTTONS;
use pz_lua::{ClassDef, Return};

use crate::support::client::enum_members::{member, members, this_name};
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::INT;

pub const LONG_NAME: &str = "zombie.input.JoypadButton";
pub const CLASS_NAME: &str = "JoypadButton";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getButtons", &[], "JoypadButton[]", |c| {
			Ok(members(c.lua(), CLASS_NAME, &BUTTONS))
		})
		.static_fn("getButtonCount", &[], "int", |_| Ok(Return::Int(BUTTONS.len() as i64)))
		.static_fn("fromIndex", &[INT], "JoypadButton", |c| {
			let name = usize::try_from(c.int(0)).ok().and_then(|i| BUTTONS.get(i));
			Ok(name.map_or(Return::Null, |name| member(c.lua(), CLASS_NAME, name)))
		})
		.static_fn("isButtonDown", &[INT, INT], "boolean", |_| Ok(Return::Bool(false)))
		.method("isDown", &[INT], "boolean", |_| Ok(Return::Bool(false)))
		.method("getNameTranslationKey", &[], "String", |c| {
			Ok(Return::Text(format!(
				"UI_optionscreen_gamepad_{CLASS_NAME}_name_{}",
				this_name(c, CLASS_NAME)?
			)))
		})
		.method("name", &[], "String", |c| Ok(Return::Text(this_name(c, CLASS_NAME)?)))
		.method("ordinal", &[], "int", |c| {
			let name = this_name(c, CLASS_NAME)?;
			Ok(Return::Int(BUTTONS.iter().position(|b| *b == name).unwrap_or(0) as i64))
		})
		.build()
}
