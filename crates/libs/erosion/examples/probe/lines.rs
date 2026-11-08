//! Output line encoding of the erosion probe.

use pz_erosion::record::Record;
use pz_erosion::square::SquareObject;
use pz_probe_kit::{dump::float_text, ordered::Json};

/// `"key":value` pairs as the text of a JSON object line.
pub fn object(fields: Vec<(&str, Json)>) -> String {
	Json::object(fields).line()
}

/// A 32-bit float as the platform prints it (shortest text that reads back, at least one digit after the point).
pub fn float(value: f32) -> Json {
	let text = float_text(value);
	Json::Float(text.parse().expect("a float prints as a number"))
}

pub fn numbers<T: Into<Json>>(values: impl Iterator<Item = T>) -> Json {
	Json::array(values.map(Into::into))
}

/// `[category, kind, last step, first appearance]`.
pub fn record(record: &Record) -> Json {
	Json::array([
		Json::text(record.category.name()),
		record.kind.into(),
		record.last_step.into(),
		record.first_appearance.into(),
	])
}

/// The object as the dump shows it: `picture`, or `picture~name` for an erosion object.
pub fn object_text(object: &SquareObject) -> String {
	match object {
		SquareObject::Map(name) => name.clone(),
		SquareObject::Erosion(made) => format!("{}~{}", made.picture, made.name),
	}
}

/// The attached pictures of the object (none for a map object).
pub fn attached(object: &SquareObject) -> Vec<String> {
	match object {
		SquareObject::Map(_) => Vec::new(),
		SquareObject::Erosion(made) => made.attached.clone(),
	}
}

pub fn strings(values: &[String]) -> Json {
	Json::texts(values)
}
