//! Reading the Lua's own objects from Rust: a global function called, a field read, a method called on an object the shipped Lua holds. Nothing is compiled or run as a chunk.

use pz_lua::{Lua, Value};

/// A view of the Lua world for the reads of the recorder.
pub struct Access<'a> {
	lua: &'a Lua,
}

impl<'a> Access<'a> {
	pub fn new(lua: &'a Lua) -> Access<'a> {
		Access { lua }
	}

	/// The result of calling the global function `name`; none when there is no such function, it fails, or it answers nil.
	pub fn call(&self, name: &str, args: &[Value]) -> Option<Value> {
		let Value::Function(function) = self.lua.globals().get_str(name).ok()? else { return None };
		let result = function.call(args).ok()?.into_iter().next()?;
		(!result.is_nil()).then_some(result)
	}

	/// The result of calling the method `name` of `target` (an object, or a table of the shipped Lua with methods); none when there is none, it fails, or it answers nil.
	pub fn method(&self, target: &Value, name: &str, args: &[Value]) -> Option<Value> {
		let Value::Function(function) = self.lua.index_get(target, &Value::text(name)).ok()? else { return None };
		let mut all = vec![target.clone()];
		all.extend_from_slice(args);
		let result = function.call(&all).ok()?.into_iter().next()?;
		(!result.is_nil()).then_some(result)
	}

	/// The field `name` of a table or object; none when it is nil.
	pub fn field(&self, target: &Value, name: &str) -> Option<Value> {
		let value = self.lua.index_get(target, &Value::text(name)).ok()?;
		(!value.is_nil()).then_some(value)
	}

	/// Element `index` (from 1) of a Lua list.
	pub fn element(&self, list: &Value, index: usize) -> Option<Value> {
		let value = self.lua.index_get(list, &Value::Number(index as f64)).ok()?;
		(!value.is_nil()).then_some(value)
	}

	/// The text the Lua's `tostring` gives for the value.
	pub fn text(&self, value: &Value) -> String {
		self.call("tostring", std::slice::from_ref(value)).and_then(|text| text.as_text()).unwrap_or_default()
	}

	pub fn number(&self, value: Option<Value>) -> Option<f64> {
		value.and_then(|value| value.as_number())
	}

	/// `x,y` of a square object.
	pub fn square_xy(&self, square: &Value) -> Option<(i64, i64)> {
		let x = self.number(self.method(square, "getX", &[]))?;
		let y = self.number(self.method(square, "getY", &[]))?;
		Some((x as i64, y as i64))
	}

	/// Whether the object is an instance of the named class.
	pub fn is_instance(&self, object: &Value, class: &str) -> bool {
		self.call("instanceof", &[object.clone(), Value::text(class)]).and_then(|answer| answer.as_bool()).unwrap_or(false)
	}
}
