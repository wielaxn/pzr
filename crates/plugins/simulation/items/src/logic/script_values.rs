//! Plain numbers read from a parsed item script, shared by the rules that build item instances. The scripts are
//! parsed by `pz-data-items`; here only the typed read and its default live.

use pz_data_items::items::{ItemScript, KeyValue};

/// The number a key was set to, widened from an integer when the key is an integer key; `default` when absent.
pub fn number_or(
	item: &ItemScript,
	key: &str,
	default: f32,
) -> f32 {
	match item.key_value(key) {
		Some(KeyValue::Number(value)) => *value,
		Some(KeyValue::Integer(value)) => *value as f32,
		_ => default,
	}
}

/// The integer a key was set to; `default` when absent.
pub fn integer_or(
	item: &ItemScript,
	key: &str,
	default: i32,
) -> i32 {
	item.key_integer(key).unwrap_or(default)
}

/// The script `Weight` of an item (default 1, never below 0: the parser raises a negative weight to 0). A hidden item whose script has no `Weight`
/// weighs nothing (measured on the 198 hidden clothing items of the build).
pub fn script_weight(item: &ItemScript) -> f32 {
	let default = if item.key_is_true("hidden") {
		HIDDEN_ITEM_WEIGHT
	} else {
		DEFAULT_SCRIPT_WEIGHT
	};
	number_or(item, "weight", default)
}

/// Weight of an item whose script has no `Weight` key (item-derived-properties, property map).
const DEFAULT_SCRIPT_WEIGHT: f32 = 1.0;
/// Weight of a hidden item whose script has no `Weight` key.
const HIDDEN_ITEM_WEIGHT: f32 = 0.0;
