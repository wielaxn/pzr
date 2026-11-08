//! Errors the Lua side reports to Rust.

use std::fmt;

use crate::value::Value;

/// A failed load or call.
#[derive(Clone, Debug)]
pub enum LuaError {
	/// A chunk did not compile.
	Syntax { chunk: String, message: String },
	/// Lua code or a native function raised an error. `value` is the raised value (a string, a table, ...);
	/// `message` is its text when it is a string, and a description otherwise; `traceback` is the Lua stack at the
	/// point of the error.
	Runtime {
		message: String,
		value: Value,
		traceback: String,
	},
	/// The VM ran out of memory.
	Memory,
	/// The error handler failed while handling an error.
	ErrorHandler,
	/// The script was stopped without an error value (a yield inside a function a library function called). No
	/// protected call in the script caught it; the call that started the script returns it.
	Halted,
	/// A Rust function reports a failure to Lua with this text; Lua sees it as an error string.
	Host(String),
}

impl LuaError {
	/// A failure raised by a Rust function, with a text Lua code sees.
	pub fn host(message: impl Into<String>) -> LuaError {
		LuaError::Host(message.into())
	}

	/// The error text: the message of a runtime error, the compile message, or the host text.
	pub fn message(&self) -> &str {
		match self {
			LuaError::Syntax { message, .. }
			| LuaError::Runtime { message, .. }
			| LuaError::Host(message) => message,
			LuaError::Memory => "out of memory",
			LuaError::ErrorHandler => "error in error handling",
			LuaError::Halted => "",
		}
	}
}

impl fmt::Display for LuaError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			LuaError::Runtime {
				message, traceback, ..
			} if !traceback.is_empty() => write!(f, "{message}\n{traceback}"),
			other => f.write_str(other.message()),
		}
	}
}

impl std::error::Error for LuaError {}
