//! Reading tables out of the VM with Lua code: the keys and values of a table, and how many entries it has.

use pz_lua::{Function, Lua, LuaError, Table, Value, engine_script};

const SURVEY_CHUNK: &str = engine_script(include_str!("../../../lua/table_survey.lua"));

/// The two Lua helpers, compiled once.
pub struct Survey {
	entries: Function,
	count: Function,
	/// The VM's `tostring`, which tells the numeric look of a Java value.
	to_text: Function,
}

impl Survey {
	/// Compiles the helpers in `lua`.
	pub fn new(lua: &Lua) -> Result<Survey, LuaError> {
		let mut helpers = lua.eval(SURVEY_CHUNK, "=survey")?.into_iter();
		match (helpers.next(), helpers.next()) {
			(Some(Value::Function(entries)), Some(Value::Function(count))) => {
				match lua.globals().get_str("tostring")? {
					Value::Function(to_text) => Ok(Survey {
						entries,
						count,
						to_text,
					}),
					_ => Err(LuaError::host("the VM has no tostring")),
				}
			}
			_ => Err(LuaError::host("the survey helpers did not compile")),
		}
	}

	/// The text-keyed entries of `table`, sorted by key.
	pub fn entries(
		&self,
		table: &Table,
	) -> Result<Vec<(String, Value)>, LuaError> {
		let results = self.entries.call(&[Value::Table(table.clone())])?;
		let Some(Value::Table(flat)) = results.into_iter().next() else {
			return Ok(Vec::new());
		};
		let mut out = Vec::new();
		for position in (1..).step_by(2) {
			let key = flat.get(&Value::Number(position as f64))?;
			let Some(name) = key.as_text() else {
				break;
			};
			out.push((name, flat.get(&Value::Number(position as f64 + 1.0))?));
		}
		out.sort_by(|a, b| a.0.cmp(&b.0));
		Ok(out)
	}

	/// The text keys of `table`, sorted.
	pub fn names(
		&self,
		table: &Table,
	) -> Result<Vec<String>, LuaError> {
		Ok(self.entries(table)?.into_iter().map(|(name, _)| name).collect())
	}

	/// The number of entries in `table`, whatever the key types.
	pub fn count(
		&self,
		table: &Table,
	) -> Result<usize, LuaError> {
		let results = self.count.call(&[Value::Table(table.clone())])?;
		Ok(results.first().and_then(Value::as_number).map_or(0, |n| n as usize))
	}
}

/// The Lua type name of a value.
pub fn type_word(value: &Value) -> &'static str {
	match value {
		Value::Nil => "nil",
		Value::Bool(_) => "boolean",
		Value::Number(_) => "number",
		Value::Str(_) => "string",
		Value::Table(_) => "table",
		Value::Function(_) => "function",
		Value::Object(_) | Value::Class(_) | Value::Other(_) => "userdata",
	}
}

impl Survey {
	/// How a class table member is classed: tables that carry a `class` key are nested class tables, and a Java value
	/// that prints like a whole number or a decimal number is a constant of a numeric type (spec bridge V12).
	pub fn kind_word(
		&self,
		value: &Value,
	) -> Result<&'static str, LuaError> {
		if let Value::Table(table) = value
			&& !table.get_str("class")?.is_nil()
		{
			return Ok("classtable");
		}
		if let Value::Object(_) | Value::Other(_) = value {
			let text = self.text_of(value)?;
			if looks_like_whole_number(&text) {
				return Ok("userdata-int");
			}
			if looks_like_decimal_number(&text) {
				return Ok("userdata-decimal");
			}
		}
		Ok(type_word(value))
	}

	fn text_of(
		&self,
		value: &Value,
	) -> Result<String, LuaError> {
		let results = self.to_text.call(std::slice::from_ref(value))?;
		Ok(results.first().and_then(Value::as_text).unwrap_or_default())
	}
}

/// An optional minus sign and digits.
fn looks_like_whole_number(text: &str) -> bool {
	let digits = text.strip_prefix('-').unwrap_or(text);
	!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

/// An optional minus sign, digits and dots, an optional exponent letter with an optional sign and digits.
fn looks_like_decimal_number(text: &str) -> bool {
	let body = text.strip_prefix('-').unwrap_or(text);
	let mantissa_end = body.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(body.len());
	if mantissa_end == 0 {
		return false;
	}
	let mut rest = &body[mantissa_end..];
	rest = rest.strip_prefix(['e', 'E']).unwrap_or(rest);
	rest = rest.strip_prefix(['-', '+']).unwrap_or(rest);
	rest.bytes().all(|b| b.is_ascii_digit())
}
