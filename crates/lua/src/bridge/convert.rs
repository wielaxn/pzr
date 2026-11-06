//! Argument matching and conversion: which Lua value fits which parameter type, and what it becomes.
//!
//! Rules from spec/lua-bridge/lua-java-bridge.md: V5 (numbers into numeric parameters), V6 (no number/text/boolean
//! conversion), V7 (numbers into Object stay doubles), V8 (nil), V9 (objects into class parameters), V10 (a Lua
//! function is never an interface), V11 (a table into an array parameter), O1 to O3 (the three passes).

use super::def::{Arg, ParamType};
use super::table::ClassTable;
use crate::lua::Lua;
use crate::value::Value;

/// Largest value of a Java char.
const CHAR_MAX: f64 = 65535.0;

/// What conversion needs to know about the VM.
pub(crate) struct Typing<'a> {
	pub lua: &'a Lua,
	pub classes: &'a ClassTable,
}

impl Typing<'_> {
	/// Pass 1 (O1): the argument already is an instance of the parameter's class. Numbers are doubles, so they
	/// never fit a primitive here.
	pub fn matches_exactly(&self, param: &ParamType, value: &Value) -> bool {
		match value {
			Value::Nil => !param.is_primitive(),
			Value::Number(_) => matches!(param, ParamType::Object | ParamType::Number),
			Value::Str(_) => matches!(param, ParamType::Text | ParamType::Object),
			Value::Bool(_) => matches!(param, ParamType::Object),
			Value::Object(object) => match param {
				ParamType::Object => true,
				ParamType::Class(name) => self.classes.is_instance_of(object.class, name),
				_ => false,
			},
			Value::Function(_) => matches!(param, ParamType::Object | ParamType::LuaFunction),
			Value::Table(_) => matches!(param, ParamType::Object | ParamType::LuaTable),
			Value::Class(_) | Value::Other(_) => matches!(param, ParamType::Object),
		}
	}

	/// Pass 2 (O2): exact, or a number meeting a numeric primitive, or a boolean meeting a boolean parameter.
	pub fn matches_primitive(&self, param: &ParamType, value: &Value) -> bool {
		match value {
			Value::Number(_) if param.is_numeric_primitive() => true,
			Value::Bool(_) if *param == ParamType::Boolean => true,
			other => self.matches_exactly(param, other),
		}
	}

	/// Pass 3 (O3): full conversion; the error is the "expected argument of type" text (E1).
	pub fn convert(&self, param: &ParamType, value: &Value) -> Result<Arg, String> {
		match self.try_convert(param, value) {
			Some(arg) => Ok(arg),
			None => Err(format!(
				"expected argument of type {}, got {}",
				param.display(),
				self.simple_name(value)
			)),
		}
	}

	fn try_convert(&self, param: &ParamType, value: &Value) -> Option<Arg> {
		if value.is_nil() {
			return Some(Arg::Null);
		}
		match (param, value) {
			(ParamType::Byte, Value::Number(n)) => Some(Arg::Int(saturate(*n, -128.0, 127.0))),
			(ParamType::Short, Value::Number(n)) => Some(Arg::Int(saturate(*n, -32768.0, 32767.0))),
			(ParamType::Int, Value::Number(n)) => Some(Arg::Int(saturate(
				*n,
				f64::from(i32::MIN),
				f64::from(i32::MAX),
			))),
			(ParamType::Long, Value::Number(n)) => Some(Arg::Int(*n as i64)),
			(ParamType::Char, Value::Number(n)) => Some(Arg::Int(saturate(*n, 0.0, CHAR_MAX))),
			(ParamType::Float, Value::Number(n)) => Some(Arg::Float(f64::from(*n as f32))),
			(ParamType::Double, Value::Number(n)) => Some(Arg::Float(*n)),
			(ParamType::Boolean, Value::Bool(b)) => Some(Arg::Bool(*b)),
			(ParamType::Text, Value::Str(bytes)) => {
				Some(Arg::Text(crate::units::decode_text(bytes)))
			}
			(ParamType::Number, Value::Number(_)) => Some(Arg::Value(value.clone())),
			(ParamType::Object, _) => Some(Arg::Value(value.clone())),
			(ParamType::LuaFunction, Value::Function(_))
			| (ParamType::LuaTable, Value::Table(_)) => Some(Arg::Value(value.clone())),
			(ParamType::Class(name), Value::Object(object)) => self
				.classes
				.is_instance_of(object.class, name)
				.then(|| Arg::Value(value.clone())),
			(ParamType::Array(element), Value::Table(_)) => self.convert_array(element, value),
			_ => None,
		}
	}

	/// V11: every element 1..#t must convert to the element type.
	fn convert_array(&self, element: &ParamType, table: &Value) -> Option<Arg> {
		let mut converted = Vec::new();
		for item in self.lua.array_items(table) {
			converted.push(self.try_convert(element, &item)?);
		}
		Some(Arg::Array(converted))
	}

	/// The short name in "expected argument of type T, got U" messages.
	pub fn simple_name(&self, value: &Value) -> String {
		match value {
			Value::Nil => "null".into(),
			Value::Bool(_) => "Boolean".into(),
			Value::Number(_) => "Double".into(),
			Value::Str(_) => "String".into(),
			Value::Function(_) => "LuaClosure".into(),
			Value::Table(_) => "KahluaTableImpl".into(),
			Value::Object(object) => self.classes.name(object.class).to_string(),
			Value::Class(_) => "Class".into(),
			Value::Other(_) => "Object".into(),
		}
	}

	/// The long name in "No implementation found" messages.
	pub fn long_name(&self, value: &Value) -> String {
		match value {
			Value::Nil => "null".into(),
			Value::Bool(_) => "java.lang.Boolean".into(),
			Value::Number(_) => "java.lang.Double".into(),
			Value::Str(_) => "java.lang.String".into(),
			Value::Function(_) => "se.krka.kahlua.vm.LuaClosure".into(),
			Value::Table(_) => "se.krka.kahlua.vm.KahluaTable".into(),
			Value::Object(object) => self.classes.long_name(object.class).to_string(),
			Value::Class(_) => "java.lang.Class".into(),
			Value::Other(_) => "java.lang.Object".into(),
		}
	}

	/// A value as the "No implementation found" message prints it, after its class name.
	pub fn value_text(&self, value: &Value) -> String {
		match value {
			Value::Nil => "null".into(),
			Value::Bool(b) => b.to_string(),
			Value::Number(n) => java_double_text(*n),
			Value::Str(bytes) => crate::units::decode_text(bytes),
			Value::Object(object) => self.classes.describe(object.class, object.bits),
			Value::Class(class) => format!("class {}", self.classes.long_name(*class)),
			Value::Table(_) | Value::Function(_) | Value::Other(_) => "?".into(),
		}
	}
}

/// V5: cut toward zero, saturate at the limits, NaN becomes 0.
fn saturate(n: f64, low: f64, high: f64) -> i64 {
	if n.is_nan() {
		return 0;
	}
	n.trunc().clamp(low, high) as i64
}

/// A double as Java prints it: `1.0`, `0.30000000000000004`, `1.0E14` (spec V1/V4 examples).
pub(crate) fn java_double_text(n: f64) -> String {
	const SCIENTIFIC_LOW: f64 = 1e-3;
	const SCIENTIFIC_HIGH: f64 = 1e7;
	if n.is_nan() {
		return "NaN".into();
	}
	if n.is_infinite() {
		return if n > 0.0 {
			"Infinity".into()
		} else {
			"-Infinity".into()
		};
	}
	if n == 0.0 {
		return if n.is_sign_negative() {
			"-0.0".into()
		} else {
			"0.0".into()
		};
	}
	let magnitude = n.abs();
	if (SCIENTIFIC_LOW..SCIENTIFIC_HIGH).contains(&magnitude) {
		let text = format!("{n}");
		return if text.contains('.') {
			text
		} else {
			format!("{text}.0")
		};
	}
	let text = format!("{n:e}");
	let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
	let mantissa = if mantissa.contains('.') {
		mantissa.to_string()
	} else {
		format!("{mantissa}.0")
	};
	format!("{mantissa}E{exponent}")
}
