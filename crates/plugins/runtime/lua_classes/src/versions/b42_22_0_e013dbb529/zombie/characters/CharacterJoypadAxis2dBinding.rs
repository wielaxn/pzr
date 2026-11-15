//! The Lua class `zombie.characters.CharacterJoypadAxis2dBinding`: the two sticks the game reads, `Movement` and `Aiming`, and the stick each is
//! bound to (spec/ui/joypad.md J20). With no controller plugged in a stick's value is 0.

use std::rc::Rc;

use pz_input::AXES_2D;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::enum_members::{member, members, this_name};
use crate::support::client::input_state::DEFAULT_STICK_BINDINGS;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT, class};

pub const LONG_NAME: &str = "zombie.characters.CharacterJoypadAxis2dBinding";
pub const CLASS_NAME: &str = "CharacterJoypadAxis2dBinding";
const STICK_CLASS: &str = "JoypadAxis2d";
/// The names of the two bindings, in the order of the enum.
const NAMES: [&str; 2] = ["Movement", "Aiming"];

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The position of the binding the method was called on.
fn this_position(c: &Cx<'_, '_, ClientState>) -> Result<usize, Exception> {
	let name = this_name(c, CLASS_NAME)?;
	NAMES
		.iter()
		.position(|own| *own == name)
		.ok_or_else(|| Exception(format!("{name} is not a stick binding")))
}

fn stick_of(c: &Cx<'_, '_, ClientState>) -> Option<usize> {
	let name = c.constant_text(0)?;
	AXES_2D.iter().position(|own| *own == name)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("allBindings", &[], "CharacterJoypadAxis2dBinding[]", |c| {
			Ok(members(c.lua(), CLASS_NAME, &NAMES))
		})
		.static_fn("fromString", &[TEXT], CLASS_NAME, |c| {
			let name = c.text(0).unwrap_or_default();
			Ok(if NAMES.contains(&name) {
				member(c.lua(), CLASS_NAME, name)
			} else {
				Return::Null
			})
		})
		.static_fn("findBindings", &[class(STICK_CLASS)], "CharacterJoypadAxis2dBinding[]", |c| {
			let stick = stick_of(c);
			let bound = *c.state.input.stick_bindings.borrow();
			let found: Vec<Return> = (0..NAMES.len())
				.filter(|&at| stick.is_some() && bound[at] == stick)
				.map(|at| member(c.lua(), CLASS_NAME, NAMES[at]))
				.collect();
			Ok(Return::Array(found))
		})
		.static_fn("setAllToDefault", &[], "void", |c| {
			*c.state.input.stick_bindings.borrow_mut() = DEFAULT_STICK_BINDINGS;
			nothing()
		})
		.method("getJoypadAxis", &[], STICK_CLASS, current_stick)
		.method("getBinding", &[], STICK_CLASS, current_stick)
		.method("setBinding", &[class(STICK_CLASS)], "void", |c| {
			let at = this_position(c)?;
			let stick = stick_of(c);
			c.state.input.stick_bindings.borrow_mut()[at] = stick;
			nothing()
		})
		.method("removeBinding", &[class(STICK_CLASS)], "void", |c| {
			let at = this_position(c)?;
			if c.state.input.stick_bindings.borrow()[at] == stick_of(c) {
				c.state.input.stick_bindings.borrow_mut()[at] = None;
			}
			nothing()
		})
		.method("moveBindingFrom", &[class(CLASS_NAME)], "void", |c| {
			let to = this_position(c)?;
			let from_name = c.constant_text(0).unwrap_or_default();
			if let Some(from) = NAMES.iter().position(|own| *own == from_name).filter(|&f| f != to)
			{
				let mut bound = c.state.input.stick_bindings.borrow_mut();
				bound[to] = bound[from];
				bound[from] = None;
			}
			nothing()
		})
		.method("setDefault", &[], "void", |c| {
			let at = this_position(c)?;
			c.state.input.stick_bindings.borrow_mut()[at] = DEFAULT_STICK_BINDINGS[at];
			nothing()
		})
		.method("getNameTranslationKey", &[], "String", |c| {
			Ok(Return::Text(format!(
				"UI_optionscreen_gamepad_{CLASS_NAME}_name_{}",
				this_name(c, CLASS_NAME)?
			)))
		})
		.method("getValueX", &[INT], "float", |_| Ok(Return::Float(0.0)))
		.method("getValueY", &[INT], "float", |_| Ok(Return::Float(0.0)))
		.method("getLength", &[INT], "float", |_| Ok(Return::Float(0.0)))
		.method("isApplied", &[INT], "boolean", |_| Ok(Return::Bool(false)))
		.method("name", &[], "String", |c| Ok(Return::Text(this_name(c, CLASS_NAME)?)))
		.method("ordinal", &[], "int", |c| Ok(Return::Int(this_position(c)? as i64)))
		.build()
}

fn current_stick(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let at = this_position(c)?;
	Ok(match c.state.input.stick_bindings.borrow()[at] {
		Some(stick) => member(c.lua(), STICK_CLASS, AXES_2D[stick]),
		None => Return::Null,
	})
}
