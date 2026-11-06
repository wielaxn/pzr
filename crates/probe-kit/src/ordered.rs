//! JSON values for probe output lines, written by `serde_json` with the fields in the order the probe gives them.
//!
//! `serde_json` sorts the keys of its own object type unless the whole workspace turns on its `preserve_order`
//! feature (which would also reorder the sidecars the renderer writes). The harness lines put `kind` first and keep
//! each probe's field order, so a probe builds a [`Json`] here instead: it holds the fields as a list and hands them
//! to `serde_json` in that order. Escaping and number text are `serde_json`'s.

use std::fmt;

use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};

/// A JSON value whose object fields keep the order they were added in.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
	Null,
	Bool(bool),
	Int(i64),
	Float(f64),
	Text(String),
	Array(Vec<Json>),
	Object(Vec<(String, Json)>),
}

impl Json {
	/// A string value.
	pub fn text(value: impl Into<String>) -> Json {
		Json::Text(value.into())
	}

	/// An array of the given values.
	pub fn array(items: impl IntoIterator<Item = Json>) -> Json {
		Json::Array(items.into_iter().collect())
	}

	/// An object with the given fields, in the given order.
	pub fn object<K: Into<String>>(fields: impl IntoIterator<Item = (K, Json)>) -> Json {
		Json::Object(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())
	}

	/// An array of strings.
	pub fn texts<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Json {
		Json::array(items.into_iter().map(Json::text))
	}

	/// The compact one-line text of the value (what a `.jsonl` line holds).
	pub fn line(&self) -> String {
		serde_json::to_string(self).expect("a JSON value always serialises")
	}
}

impl fmt::Display for Json {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(&self.line())
	}
}

impl Serialize for Json {
	fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		match self {
			Json::Null => serializer.serialize_unit(),
			Json::Bool(value) => serializer.serialize_bool(*value),
			Json::Int(value) => serializer.serialize_i64(*value),
			Json::Float(value) => serializer.serialize_f64(*value),
			Json::Text(value) => serializer.serialize_str(value),
			Json::Array(items) => {
				let mut seq = serializer.serialize_seq(Some(items.len()))?;
				for item in items {
					seq.serialize_element(item)?;
				}
				seq.end()
			}
			Json::Object(fields) => {
				let mut map = serializer.serialize_map(Some(fields.len()))?;
				for (key, value) in fields {
					map.serialize_entry(key, value)?;
				}
				map.end()
			}
		}
	}
}

impl From<bool> for Json {
	fn from(value: bool) -> Json {
		Json::Bool(value)
	}
}

/// Whole numbers below this size print without a fraction, as Rust's own number text does (`5`, not `5.0`).
const WHOLE_NUMBER_LIMIT: f64 = 1e15;

impl From<f64> for Json {
	/// A whole number is written without a fraction, anything else as the shortest text that reads back.
	fn from(value: f64) -> Json {
		if value.fract() == 0.0 && value.abs() < WHOLE_NUMBER_LIMIT {
			Json::Int(value as i64)
		} else {
			Json::Float(value)
		}
	}
}

impl From<f32> for Json {
	/// Like the `f64` conversion, but the digits are the shortest text of the `f32` (`0.1`, not `0.10000000149011612`).
	fn from(value: f32) -> Json {
		match value.to_string().parse::<f64>() {
			Ok(shortest) => Json::from(shortest),
			Err(_) => Json::Null,
		}
	}
}

macro_rules! json_from_integer {
	($($kind:ty),*) => {$(
		impl From<$kind> for Json {
			fn from(value: $kind) -> Json {
				Json::Int(i64::from(value))
			}
		}
	)*};
}
json_from_integer!(i8, i16, i32, i64, u8, u16, u32);

impl From<usize> for Json {
	fn from(value: usize) -> Json {
		Json::Int(i64::try_from(value).expect("a count fits in 63 bits"))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn keeps_field_order_and_escapes_text() {
		let line = Json::object([
			("kind", Json::text("event")),
			("n", Json::texts(["a\"b", "c\n"])),
			("count", 3_usize.into()),
			("ok", true.into()),
		]);
		assert_eq!(
			line.line(),
			r#"{"kind":"event","n":["a\"b","c\n"],"count":3,"ok":true}"#
		);
	}
}
