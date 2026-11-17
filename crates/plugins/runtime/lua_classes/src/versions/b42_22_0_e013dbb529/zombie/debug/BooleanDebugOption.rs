//! The Lua class `zombie.debug.BooleanDebugOption`: one option of the debug registry (spec/ui/debug-mode.md DB31, DB32). The raw name of an object is the
//! option's place in the registry. The value read of a debug-only option is its default outside debug mode, whatever was stored.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return, Value};

use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::BOOLEAN;

pub const LONG_NAME: &str = "zombie.debug.BooleanDebugOption";
const CLASS_NAME: &str = "BooleanDebugOption";
/// The type name the options answer.
const TYPE_NAME: &str = "boolean";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn place(c: &Cx<'_, '_, ClientState>) -> Result<usize, Exception> {
	let place = c.this_raw()? as usize;
	if c.state.debug.options.borrow().option(place).is_none() {
		return Err(Exception("the option is not in the registry".to_owned()));
	}
	Ok(place)
}

fn read<R>(
	c: &Cx<'_, '_, ClientState>,
	f: impl FnOnce(&pz_options::DebugOptions, usize) -> R,
) -> Result<R, Exception> {
	let place = place(c)?;
	Ok(f(&c.state.debug.options.borrow(), place))
}

fn text_of(value: bool) -> Return {
	Return::Text(
		if value {
			"true"
		} else {
			"false"
		}
		.to_owned(),
	)
}

/// Stores a value and calls the function the Lua set on the option when what it reads changed.
fn store(
	c: &Cx<'_, '_, ClientState>,
	value: bool,
) -> Result<Return, Exception> {
	let place = place(c)?;
	let changed = c.state.debug.options.borrow_mut().set_value(place, value);
	if changed {
		// pzr:dev D1063 the change callback is called with the new value; the stock's argument is not measured
		let callback = c.state.debug.change_callbacks.borrow().get(&place).cloned();
		if let Some(Value::Function(function)) = callback {
			let _ = function.call(&[Value::Bool(value)]);
		}
	}
	nothing()
}

pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getName", &[], "String", |c| {
			read(c, |options, place| {
				Return::Text(options.option(place).expect("checked").name.clone())
			})
		})
		.method("getValue", &[], "boolean", |c| {
			read(c, |options, place| Return::Bool(options.value(place)))
		})
		.method("setValue", &[BOOLEAN], "void", |c| store(c, c.bool(0)))
		.method("getDefaultValue", &[], "boolean", |c| {
			read(c, |options, place| Return::Bool(options.option(place).expect("checked").default))
		})
		.method("isDebugOnly", &[], "boolean", |c| {
			read(c, |options, place| {
				Return::Bool(options.option(place).expect("checked").debug_only)
			})
		})
		// the stock answers the default as the text of the tooltip and of the value strings (spec DB32)
		.method("getTooltip", &[], "String", |c| {
			read(c, |options, place| text_of(options.option(place).expect("checked").default))
		})
		.method("getValueAsString", &[], "String", |c| {
			read(c, |options, place| text_of(options.option(place).expect("checked").default))
		})
		.method("getValueAsLuaString", &[], "String", |c| {
			read(c, |options, place| text_of(options.option(place).expect("checked").default))
		})
		.method("getType", &[], "String", |_| Ok(Return::Text(TYPE_NAME.to_owned())))
		.method("resetToDefault", &[], "void", |c| {
			let place = place(c)?;
			c.state.debug.options.borrow_mut().reset_to_default(place);
			nothing()
		})
		.method("setDefaultToCurrentValue", &[], "void", |c| {
			let place = place(c)?;
			c.state.debug.options.borrow_mut().set_default_to_current(place);
			nothing()
		})
		.method("setOnChangeCallback", &[ParamType::LuaFunction], "void", |c| {
			let place = place(c)?;
			if let Some(function) = c.value(0) {
				c.state.debug.change_callbacks.borrow_mut().insert(place, function);
			}
			nothing()
		})
		.build()
}
