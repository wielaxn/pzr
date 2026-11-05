//! Output line encoding of the erosion probe.

use pz_erosion::record::Record;
use pz_erosion::square::SquareObject;
use pz_probe_kit::{dump::float_text, json};

/// `"key":value` pairs as a JSON object.
pub fn object(fields: Vec<(&str, String)>) -> String {
	let fields: Vec<(String, String)> = fields
		.into_iter()
		.map(|(key, value)| (key.to_owned(), value))
		.collect();
	json::object(&fields)
}

pub fn float(value: f32) -> String {
	float_text(value)
}

pub fn numbers<T: ToString>(values: impl Iterator<Item = T>) -> String {
	json::array(&values.map(|value| value.to_string()).collect::<Vec<_>>())
}

/// `[category, kind, last step, first appearance]`.
pub fn record(record: &Record) -> String {
	json::array(&[
		json::string(record.category.name()),
		record.kind.to_string(),
		record.last_step.to_string(),
		record.first_appearance.to_string(),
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

pub fn strings(values: &[String]) -> String {
	json::array(
		&values
			.iter()
			.map(|value| json::string(value))
			.collect::<Vec<_>>(),
	)
}
