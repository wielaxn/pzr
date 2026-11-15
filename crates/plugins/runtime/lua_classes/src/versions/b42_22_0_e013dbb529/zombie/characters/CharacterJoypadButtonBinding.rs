//! The Lua class `zombie.characters.CharacterJoypadButtonBinding`: the controls of the game that a controller input does, one member for each
//! (`Aim`, `Attack`, `Interact`, ...), with the input each is bound to now and the editing of it (spec/ui/joypad.md J20). The shipped Lua applies the
//! preset the option `gamepadBindingPreset` names through these members, and the controller screens edit them.

use std::rc::Rc;

use pz_input::{AXES_1D, AXES_2D, BUTTONS, JoypadInput};
use pz_lua::{ClassDef, Return};

use crate::support::client::enum_members::{member, members, this_name};
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{FLOAT, INT, class};

pub const LONG_NAME: &str = "zombie.characters.CharacterJoypadButtonBinding";
pub const CLASS_NAME: &str = "CharacterJoypadButtonBinding";
const BUTTON_CLASS: &str = "JoypadButton";
const AXIS_1D_CLASS: &str = "JoypadAxis1d";
const AXIS_2D_CLASS: &str = "JoypadAxis2d";
/// The open end of an axis range given with a lower end only (J20).
const OPEN_END: f32 = pz_input::logic::joypad_bindings::OPEN_MAXIMUM;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// Which kind of input an argument is.
#[derive(Clone, Copy)]
enum Kind {
	Button,
	Axis1d,
	Axis2d,
}

impl Kind {
	fn class(self) -> &'static str {
		match self {
			Kind::Button => BUTTON_CLASS,
			Kind::Axis1d => AXIS_1D_CLASS,
			Kind::Axis2d => AXIS_2D_CLASS,
		}
	}

	fn names(self) -> &'static [&'static str] {
		match self {
			Kind::Button => &BUTTONS,
			Kind::Axis1d => &AXES_1D,
			Kind::Axis2d => &AXES_2D,
		}
	}

	/// The input the member named by argument `index` stands for, with the range `min` to `max` for an axis.
	fn input(
		self,
		c: &Cx<'_, '_, ClientState>,
		index: usize,
		range: (f32, f32),
	) -> Option<JoypadInput> {
		let name = c.constant_text(index)?;
		let at = self.names().iter().position(|n| *n == name)?;
		Some(match self {
			Kind::Button => JoypadInput::Button(at),
			Kind::Axis1d => JoypadInput::Axis1d {
				axis: at,
				min: range.0,
				max: range.1,
			},
			Kind::Axis2d => JoypadInput::Axis2d {
				axis: at,
				min: range.0,
				max: range.1,
			},
		})
	}
}

const KINDS: [Kind; 3] = [Kind::Button, Kind::Axis1d, Kind::Axis2d];

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let mut def = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME);
	def = statics(def);
	def = reading_members(def);
	def = editing_members(def);
	for kind in KINDS {
		def = def.method("containsBinding", &[class(kind.class())], "boolean", move |c| {
			let wanted = kind.input(c, 0, (0.0, 0.0));
			let found =
				wanted.is_some_and(|input| binding(c).is_ok_and(|own| own.same_input(input)));
			Ok(Return::Bool(found))
		});
	}
	def.build()
}

fn statics(def: StateClass<ClientState>) -> StateClass<ClientState> {
	let mut def = def
		.static_fn("allBindings", &[], "CharacterJoypadButtonBinding[]", |c| {
			let names: Vec<&str> = c.state.input.character_bindings.borrow().names().to_vec();
			Ok(members(c.lua(), CLASS_NAME, &names))
		})
		.static_fn(
			"fromString",
			&[crate::support::params::TEXT],
			"CharacterJoypadButtonBinding",
			|c| {
				let name = c.text(0).unwrap_or_default();
				let known = c.state.input.character_bindings.borrow().position_of(name).is_some();
				Ok(if known {
					member(c.lua(), CLASS_NAME, name)
				} else {
					Return::Null
				})
			},
		)
		.static_fn("setAllToDefault", &[], "void", |c| {
			c.state.input.character_bindings.borrow_mut().set_all_to_default();
			nothing()
		});
	for kind in KINDS {
		def = def.static_fn(
			"findBindings",
			&[class(kind.class())],
			"CharacterJoypadButtonBinding[]",
			move |c| {
				let Some(input) = kind.input(c, 0, (0.0, 0.0)) else {
					return Ok(Return::Array(Vec::new()));
				};
				let table = c.state.input.character_bindings.borrow();
				let found: Vec<Return> = table
					.find(input)
					.into_iter()
					.map(|at| member(c.lua(), CLASS_NAME, table.names()[at]))
					.collect();
				Ok(Return::Array(found))
			},
		);
	}
	def.static_fn("findBinding", &[class(BUTTON_CLASS)], CLASS_NAME, |c| {
		let Some(input) = Kind::Button.input(c, 0, (0.0, 0.0)) else {
			return Ok(Return::Null);
		};
		let table = c.state.input.character_bindings.borrow();
		Ok(table
			.find(input)
			.first()
			.map_or(Return::Null, |&at| member(c.lua(), CLASS_NAME, table.names()[at])))
	})
}

/// The position of the control the method was called on.
fn control(c: &Cx<'_, '_, ClientState>) -> Result<usize, pz_lua::Exception> {
	let name = this_name(c, CLASS_NAME)?;
	c.state
		.input
		.character_bindings
		.borrow()
		.position_of(&name)
		.ok_or_else(|| pz_lua::Exception(format!("{name} is not a control with a joypad binding")))
}

fn binding(c: &Cx<'_, '_, ClientState>) -> Result<JoypadInput, pz_lua::Exception> {
	Ok(c.state.input.character_bindings.borrow().binding(control(c)?))
}

fn reading_members(def: StateClass<ClientState>) -> StateClass<ClientState> {
	def.method("getJoypadButton", &[], BUTTON_CLASS, |c| {
		Ok(match binding(c)? {
			JoypadInput::Button(at) => member(c.lua(), BUTTON_CLASS, BUTTONS[at]),
			_ => Return::Null,
		})
	})
	.method("getJoypadAxis1d", &[], AXIS_1D_CLASS, |c| {
		Ok(match binding(c)? {
			JoypadInput::Axis1d {
				axis,
				..
			} => member(c.lua(), AXIS_1D_CLASS, AXES_1D[axis]),
			_ => Return::Null,
		})
	})
	.method("getJoypadAxis2d", &[], AXIS_2D_CLASS, |c| {
		Ok(match binding(c)? {
			JoypadInput::Axis2d {
				axis,
				..
			} => member(c.lua(), AXIS_2D_CLASS, AXES_2D[axis]),
			_ => Return::Null,
		})
	})
	.method("getAxisMinThreshold", &[], "float", |c| Ok(Return::Float(binding(c)?.minimum())))
	.method("getAxisMaxThreshold", &[], "float", |c| Ok(Return::Float(binding(c)?.maximum())))
	.method("isAxisMaxThresholdInfinity", &[], "boolean", |c| {
		Ok(Return::Bool(binding(c)?.is_open()))
	})
	.method("getNameTranslationKey", &[], "String", |c| {
		Ok(Return::Text(format!(
			"UI_optionscreen_gamepad_{CLASS_NAME}_name_{}",
			this_name(c, CLASS_NAME)?
		)))
	})
	.method("isDown", &[INT], "boolean", |_| Ok(Return::Bool(false)))
	.method("name", &[], "String", |c| Ok(Return::Text(this_name(c, CLASS_NAME)?)))
	.method("ordinal", &[], "int", |c| Ok(Return::Int(control(c)? as i64)))
}

fn editing_members(mut def: StateClass<ClientState>) -> StateClass<ClientState> {
	for kind in KINDS {
		def = def
			.method("addBinding", &[class(kind.class())], "void", move |c| {
				let at = control(c)?;
				if let Some(input) = kind.input(c, 0, (0.0, OPEN_END)) {
					c.state.input.character_bindings.borrow_mut().add_binding(at, input);
				}
				nothing()
			})
			.method("removeBinding", &[class(kind.class())], "void", move |c| {
				let at = control(c)?;
				if let Some(input) = kind.input(c, 0, (0.0, 0.0)) {
					c.state.input.character_bindings.borrow_mut().remove_binding(at, input);
				}
				nothing()
			});
	}
	def = def.method("setBinding", &[class(BUTTON_CLASS)], "void", |c| {
		set_binding(c, Kind::Button, (0.0, 0.0))
	});
	for kind in [Kind::Axis1d, Kind::Axis2d] {
		def = def
			.method("setBinding", &[class(kind.class()), FLOAT], "void", move |c| {
				set_binding(c, kind, (c.float32(1), OPEN_END))
			})
			.method("setBinding", &[class(kind.class()), FLOAT, FLOAT], "void", move |c| {
				set_binding(c, kind, (c.float32(1), c.float32(2)))
			});
	}
	def.method("moveBindingFrom", &[class(CLASS_NAME)], "void", |c| {
		let to = control(c)?;
		let from_name = c.constant_text(0).unwrap_or_default();
		let from = c.state.input.character_bindings.borrow().position_of(&from_name);
		if let Some(from) = from {
			c.state.input.character_bindings.borrow_mut().move_binding(to, from);
		}
		nothing()
	})
	.method("setDefault", &[], "void", |c| {
		let at = control(c)?;
		c.state.input.character_bindings.borrow_mut().set_default(at);
		nothing()
	})
}

fn set_binding(
	c: &Cx<'_, '_, ClientState>,
	kind: Kind,
	range: (f32, f32),
) -> Result<Return, pz_lua::Exception> {
	let at = control(c)?;
	if let Some(input) = kind.input(c, 0, range) {
		c.state.input.character_bindings.borrow_mut().set_binding(at, input);
	}
	nothing()
}
