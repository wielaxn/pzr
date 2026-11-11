//! The Lua class `zombie.input.JoypadAxis2d`: the two sticks of a controller. With no controller plugged in a stick rests at 0 and is not applied
//! (spec/ui/joypad.md J7, J9).

use std::rc::Rc;

use pz_input::AXES_2D;
use pz_lua::{ClassDef, Return};

use crate::support::client::enum_members::{members, this_name};
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::INT;

pub const LONG_NAME: &str = "zombie.input.JoypadAxis2d";
pub const CLASS_NAME: &str = "JoypadAxis2d";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getAxes", &[], "JoypadAxis2d[]", |c| Ok(members(c.lua(), CLASS_NAME, &AXES_2D)))
		.method("getValueX", &[INT], "float", |_| Ok(Return::Float(0.0)))
		.method("getValueY", &[INT], "float", |_| Ok(Return::Float(0.0)))
		.method("getLength", &[INT], "float", |_| Ok(Return::Float(0.0)))
		.method("isApplied", &[INT], "boolean", |_| Ok(Return::Bool(false)))
		.method("getNameTranslationKey", &[], "String", |c| {
			Ok(Return::Text(format!(
				"UI_optionscreen_gamepad_{CLASS_NAME}_name_{}",
				this_name(c, CLASS_NAME)?
			)))
		})
		.method("name", &[], "String", |c| Ok(Return::Text(this_name(c, CLASS_NAME)?)))
		.method("ordinal", &[], "int", |c| {
			let name = this_name(c, CLASS_NAME)?;
			Ok(Return::Int(AXES_2D.iter().position(|a| *a == name).unwrap_or(0) as i64))
		})
		.build()
}
