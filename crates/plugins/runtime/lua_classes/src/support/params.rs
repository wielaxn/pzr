//! The parameter types and the empty result the class files share.

use pz_lua::{Exception, ParamType, Return};

pub const TEXT: ParamType = ParamType::Text;
pub const FLOAT: ParamType = ParamType::Float;
pub const DOUBLE: ParamType = ParamType::Double;
pub const INT: ParamType = ParamType::Int;
pub const LONG: ParamType = ParamType::Long;
pub const BOOLEAN: ParamType = ParamType::Boolean;

/// A parameter of the class with this Lua name.
pub fn class(name: &str) -> ParamType {
	ParamType::Class(name.to_owned())
}

/// The result of a method that returns nothing.
pub fn nothing() -> Result<Return, Exception> {
	Ok(Return::Void)
}
