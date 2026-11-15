//! Lua values as Rust sees them.
//!
//! Numbers, strings and booleans are copied out of the VM. Tables, functions, userdata and other values stay in the
//! VM, and a [`Value`] holds a registry reference that is released when the last copy is dropped. Do not keep
//! [`Value`]s in closures registered in the same VM: they keep the VM alive and a cycle would leak it.

use std::fmt;
use std::rc::Rc;

use crate::bridge::ClassId;
use crate::error::LuaError;
use crate::handle::HandleBits;
use crate::lua::Inner;

/// A registry reference to a VM value, released on drop.
#[derive(Clone)]
pub struct Ref(Rc<RefSlot>);

struct RefSlot {
	lua: Rc<Inner>,
	key: i32,
}

impl Ref {
	pub(crate) fn new(lua: Rc<Inner>, key: i32) -> Ref {
		Ref(Rc::new(RefSlot { lua, key }))
	}

	pub(crate) fn key(&self) -> i32 {
		self.0.key
	}

	pub(crate) fn lua(&self) -> &Rc<Inner> {
		&self.0.lua
	}
}

impl Drop for RefSlot {
	fn drop(&mut self) {
		if !self.lua.state.is_closed() {
			self.lua.raw().drop_ref(self.key);
		}
	}
}

/// A Lua table.
#[derive(Clone)]
pub struct Table(pub(crate) Ref);

/// A Lua function (Lua or native).
#[derive(Clone)]
pub struct Function(pub(crate) Ref);

/// An engine object seen from Lua: a userdata holding a handle and a class.
#[derive(Clone)]
pub struct Object {
	pub(crate) reference: Ref,
	/// The handle the userdata holds.
	pub bits: HandleBits,
	/// The object's exact class.
	pub class: ClassId,
}

/// Any Lua value.
#[derive(Clone)]
pub enum Value {
	Nil,
	Bool(bool),
	Number(f64),
	/// A string: the VM bytes of a sequence of UTF-16 units (see [`crate::units`]); [`Value::text`] and
	/// [`Value::as_text`] convert.
	Str(Vec<u8>),
	Table(Table),
	Function(Function),
	/// An engine object (a handle with a class).
	Object(Object),
	/// The value of `Class.class`.
	Class(ClassId),
	/// A thread, a foreign userdata or anything else the crate does not model.
	Other(Ref),
}

impl Value {
	/// A string value from text (the VM bytes of its UTF-16 units, see [`crate::units`]).
	pub fn text(text: &str) -> Value {
		Value::Str(crate::units::encode_text(text))
	}

	/// The number, if this is one.
	pub fn as_number(&self) -> Option<f64> {
		match self {
			Value::Number(n) => Some(*n),
			_ => None,
		}
	}

	/// The string as text (a lone surrogate unit is `?`, see [`crate::units`]), if this is a string.
	pub fn as_text(&self) -> Option<String> {
		match self {
			Value::Str(bytes) => Some(crate::units::decode_text(bytes)),
			_ => None,
		}
	}

	/// The boolean, if this is one.
	pub fn as_bool(&self) -> Option<bool> {
		match self {
			Value::Bool(b) => Some(*b),
			_ => None,
		}
	}

	/// True for nil.
	pub fn is_nil(&self) -> bool {
		matches!(self, Value::Nil)
	}

	/// The object, if this is one.
	pub fn as_object(&self) -> Option<&Object> {
		match self {
			Value::Object(object) => Some(object),
			_ => None,
		}
	}

	/// The table, if this is one.
	pub fn as_table(&self) -> Option<&Table> {
		match self {
			Value::Table(table) => Some(table),
			_ => None,
		}
	}
}

impl fmt::Debug for Value {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Value::Nil => f.write_str("nil"),
			Value::Bool(b) => write!(f, "{b}"),
			Value::Number(n) => write!(f, "{n}"),
			Value::Str(bytes) => write!(f, "{:?}", crate::units::decode_text(bytes)),
			Value::Table(_) => f.write_str("table"),
			Value::Function(_) => f.write_str("function"),
			Value::Object(object) => {
				write!(f, "object(class {}, {:?})", object.class.0, object.bits)
			}
			Value::Class(class) => write!(f, "class({})", class.0),
			Value::Other(_) => f.write_str("userdata"),
		}
	}
}

impl From<f64> for Value {
	fn from(n: f64) -> Value {
		Value::Number(n)
	}
}

impl From<bool> for Value {
	fn from(b: bool) -> Value {
		Value::Bool(b)
	}
}

impl From<&str> for Value {
	fn from(text: &str) -> Value {
		Value::text(text)
	}
}

impl Table {
	/// `table[key]`, with metamethods; an error if one of them fails.
	pub fn get(&self, key: &Value) -> Result<Value, LuaError> {
		let lua = crate::Lua::from_inner(self.0.lua().clone());
		lua.index_get(&Value::Table(self.clone()), key)
	}

	/// `table[name]` for a text key.
	pub fn get_str(&self, name: &str) -> Result<Value, LuaError> {
		self.get(&Value::text(name))
	}

	/// `table[key] = value`, with metamethods; an error if one of them fails.
	pub fn set(&self, key: &Value, value: &Value) -> Result<(), LuaError> {
		let lua = crate::Lua::from_inner(self.0.lua().clone());
		lua.index_set(&Value::Table(self.clone()), key, value)
	}

	/// `table[name] = value` for a text key.
	pub fn set_str(&self, name: &str, value: &Value) -> Result<(), LuaError> {
		self.set(&Value::text(name), value)
	}
}

impl Function {
	/// Calls the function in protected mode and returns every result.
	pub fn call(&self, args: &[Value]) -> Result<Vec<Value>, LuaError> {
		crate::Lua::from_inner(self.0.lua().clone()).call_function(self, args)
	}
}
