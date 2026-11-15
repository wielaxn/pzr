//! The Lua class `zombie.input.JoypadAxis1d`: the triggers and the stick components of a controller. With no controller plugged in every value
//! is 0 (spec/ui/joypad.md J7, J10).

use std::rc::Rc;

use pz_input::AXES_1D;
use pz_lua::{ClassDef, Return};

use crate::support::client::enum_members::{member, members, this_name};
use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{FLOAT, INT};

pub const LONG_NAME: &str = "zombie.input.JoypadAxis1d";
pub const CLASS_NAME: &str = "JoypadAxis1d";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getAxes", &[], "JoypadAxis1d[]", |c| Ok(members(c.lua(), CLASS_NAME, &AXES_1D)))
		.static_fn("getAxisCount", &[], "int", |_| Ok(Return::Int(AXES_1D.len() as i64)))
		.static_fn("fromIndex", &[INT], "JoypadAxis1d", |c| {
			let name = usize::try_from(c.int(0)).ok().and_then(|i| AXES_1D.get(i));
			Ok(name.map_or(Return::Null, |name| member(c.lua(), CLASS_NAME, name)))
		})
		.method("getValue", &[INT], "float", |_| Ok(Return::Float(0.0)))
		.method("getDeadZone", &[INT], "float", |_| Ok(Return::Float(0.0)))
		.method("setDeadZone", &[INT, FLOAT], "void", |_| nothing())
		.method("getNameTranslationKey", &[], "String", |c| {
			Ok(Return::Text(format!(
				"UI_optionscreen_gamepad_{CLASS_NAME}_name_{}",
				this_name(c, CLASS_NAME)?
			)))
		})
		.method("name", &[], "String", |c| Ok(Return::Text(this_name(c, CLASS_NAME)?)))
		.method("ordinal", &[], "int", |c| {
			let name = this_name(c, CLASS_NAME)?;
			Ok(Return::Int(AXES_1D.iter().position(|a| *a == name).unwrap_or(0) as i64))
		})
		.build()
}
