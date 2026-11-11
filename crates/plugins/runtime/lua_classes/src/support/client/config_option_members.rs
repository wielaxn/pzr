//! The option objects of `getCore():getOptionByIndex(i)` (spec/ui/options.md O9): an object stands for the i-th option of the list the Lua can see (the
//! 136 options of `getOptionCount`, in the order of the declaration), reads and writes the value of that option and says what it is.

use pz_data_options::client::ClientKind;
use pz_lua::{ParamType, Return};

use super::ClientState;
use super::option_members::change_option;
use super::state_class::{Cx, StateClass, nothing, object};
use crate::support::params::{BOOLEAN, DOUBLE, INT, TEXT};

/// The class of the objects of options that no typed class stands for (the lists of numbers).
pub const BASE_CLASS: &str = "ConfigOption";
pub const BOOLEAN_CLASS: &str = "BooleanConfigOption";
pub const INTEGER_CLASS: &str = "IntegerConfigOption";
pub const DOUBLE_CLASS: &str = "DoubleConfigOption";
pub const STRING_CLASS: &str = "StringConfigOption";

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;

/// Which typed members a class gets.
pub enum ClientKindShape {
	Boolean,
	Integer,
	Double,
	Text,
}

/// The Lua class of the object for an option kind.
pub fn class_of(kind: &ClientKind) -> &'static str {
	match kind {
		ClientKind::Boolean => BOOLEAN_CLASS,
		ClientKind::Integer {
			..
		} => INTEGER_CLASS,
		ClientKind::Double {
			..
		} => DOUBLE_CLASS,
		ClientKind::Text {
			..
		} => STRING_CLASS,
		_ => BASE_CLASS,
	}
}

/// The word `getType` answers with.
fn type_word(kind: &ClientKind) -> &'static str {
	match kind {
		ClientKind::Boolean => "boolean",
		ClientKind::Integer {
			..
		} => "integer",
		ClientKind::Double {
			..
		} => "double",
		ClientKind::Text {
			..
		} => "string",
		_ => "array",
	}
}

/// The option object for the i-th option of the list, or nil past its end.
pub fn option_object(
	state: &ClientState,
	index: usize,
) -> Return {
	let options = state.options.borrow();
	let Some(def) = options.listed(index) else {
		return Return::Null;
	};
	object(class_of(&def.kind), index as u64)
}

/// The name of the option the object stands for.
fn this_name(c: &Context<'_, '_>) -> Result<String, pz_lua::Exception> {
	let index = c.this_raw()? as usize;
	let options = c.state.options.borrow();
	options
		.listed(index)
		.map(|def| def.name.clone())
		.ok_or_else(|| pz_lua::Exception("the option object is not an option".to_owned()))
}

/// The members every option object has.
pub fn with_base_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getName", &[], "String", |c| Ok(Return::Text(this_name(c)?)))
		.method("getType", &[], "String", |c| {
			let name = this_name(c)?;
			let options = c.state.options.borrow();
			let kind = options.def(&name).map(|def| type_word(&def.kind)).unwrap_or_default();
			Ok(Return::Text(kind.to_owned()))
		})
		.method("getValueAsString", &[], "String", |c| {
			let name = this_name(c)?;
			Ok(Return::Text(c.state.options.borrow().value(&name).to_owned()))
		})
		.method("getTooltip", &[], "String", |_| Ok(Return::Null))
		.method("isValidString", &[TEXT], "boolean", |c| {
			let name = this_name(c)?;
			let mut copy = c.state.options.borrow().store().options().clone();
			Ok(Return::Bool(copy.set_text(&name, c.text(0).unwrap_or_default())))
		})
		.method("parse", &[TEXT], "void", |c| {
			let name = this_name(c)?;
			change_option(c, &name, c.text(0).unwrap_or_default())?;
			nothing()
		})
		.method("resetToDefault", &[], "void", |c| {
			let name = this_name(c)?;
			let default = c.state.options.borrow().def(&name).map(|def| def.default.clone());
			if let Some(text) = default {
				change_option(c, &name, &text)?;
			}
			nothing()
		})
		.method("setDefaultToCurrentValue", &[], "void", |_| nothing())
}

/// The members of the objects of one typed class: the value, its default and its range.
pub fn with_typed_members(
	class: StateClass<ClientState>,
	kind: &ClientKindShape,
) -> StateClass<ClientState> {
	match kind {
		ClientKindShape::Boolean => class
			.method("getValue", &[], "boolean", |c| {
				Ok(Return::Bool(c.state.options.borrow().flag(&this_name(c)?)))
			})
			.method("getDefaultValue", &[], "boolean", |c| {
				Ok(Return::Bool(default_text(c)? == "true"))
			})
			.method("setValue", &[BOOLEAN], "void", |c| {
				change_option(c, &this_name(c)?, &c.bool(0).to_string())?;
				nothing()
			}),
		ClientKindShape::Integer => class
			.method("getValue", &[], "int", |c| {
				Ok(Return::Int(c.state.options.borrow().whole(&this_name(c)?)))
			})
			.method("getDefaultValue", &[], "int", |c| {
				Ok(Return::Int(default_text(c)?.parse().unwrap_or(0)))
			})
			.method("getMin", &[], "int", |c| Ok(Return::Int(range_of(c)?.0 as i64)))
			.method("getMax", &[], "int", |c| Ok(Return::Int(range_of(c)?.1 as i64)))
			.method("setValue", &[INT], "void", |c| {
				change_option(c, &this_name(c)?, &c.int(0).to_string())?;
				nothing()
			}),
		ClientKindShape::Double => class
			.method("getValue", &[], "double", |c| {
				Ok(Return::Double(c.state.options.borrow().decimal(&this_name(c)?)))
			})
			.method("getDefaultValue", &[], "double", |c| {
				Ok(Return::Double(default_text(c)?.parse().unwrap_or(0.0)))
			})
			.method("getMin", &[], "double", |c| Ok(Return::Double(range_of(c)?.0)))
			.method("getMax", &[], "double", |c| Ok(Return::Double(range_of(c)?.1)))
			.method("setValue", &[DOUBLE], "void", |c| {
				change_option(c, &this_name(c)?, &pz_data::text_number::double_text(c.float(0)))?;
				nothing()
			}),
		ClientKindShape::Text => class
			.method("getValue", &[], "String", |c| {
				Ok(Return::Text(c.state.options.borrow().value(&this_name(c)?).to_owned()))
			})
			.method("getDefaultValue", &[], "String", |c| Ok(Return::Text(default_text(c)?)))
			.method("setValue", &[TEXT], "void", |c| {
				change_option(c, &this_name(c)?, c.text(0).unwrap_or_default())?;
				nothing()
			}),
	}
}

fn default_text(c: &Context<'_, '_>) -> Result<String, pz_lua::Exception> {
	let name = this_name(c)?;
	let options = c.state.options.borrow();
	Ok(options.def(&name).map(|def| def.default.clone()).unwrap_or_default())
}

fn range_of(c: &Context<'_, '_>) -> Result<(f64, f64), pz_lua::Exception> {
	let name = this_name(c)?;
	let options = c.state.options.borrow();
	Ok(match options.def(&name).map(|def| &def.kind) {
		Some(ClientKind::Integer {
			min,
			max,
		}) => (*min as f64, *max as f64),
		Some(ClientKind::Double {
			min,
			max,
		}) => (*min, *max),
		_ => (0.0, 0.0),
	})
}

/// `getOptionCount` and `getOptionByIndex` of `Core`.
pub fn with_listing_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getOptionCount", &[], "int", |c| {
			Ok(Return::Int(c.state.options.borrow().listed_count() as i64))
		})
		.method("getOptionByIndex", &[ParamType::Int], "ConfigOption", |c| {
			Ok(usize::try_from(c.int(0))
				.map_or(Return::Null, |index| option_object(c.state, index)))
		})
}
