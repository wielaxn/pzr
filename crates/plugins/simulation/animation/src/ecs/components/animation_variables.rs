//! The animation variables of an actor: what the state machine's conditions and the nodes' conditions and speeds read.

use std::collections::BTreeMap;

use crate::types::VariableValue;

/// The animation variables of an actor. Names are matched ignoring case. A variable that was never set reads as an empty text, a false
/// flag and the number 0 (animation-state AS6, AS11). The variables are kept in name order so that the state hash of two runs agrees.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationVariables {
	values: BTreeMap<String, VariableValue>,
}

impl AnimationVariables {
	pub fn set(
		&mut self,
		name: &str,
		value: VariableValue,
	) {
		self.values.insert(name.to_ascii_lowercase(), value);
	}

	pub fn set_flag(
		&mut self,
		name: &str,
		value: bool,
	) {
		self.set(name, VariableValue::Flag(value));
	}

	pub fn set_number(
		&mut self,
		name: &str,
		value: f32,
	) {
		self.set(name, VariableValue::Number(value));
	}

	pub fn set_text(
		&mut self,
		name: &str,
		value: &str,
	) {
		self.set(name, VariableValue::Text(value.to_owned()));
	}

	pub fn clear(
		&mut self,
		name: &str,
	) {
		self.values.remove(&name.to_ascii_lowercase());
	}

	pub fn get(
		&self,
		name: &str,
	) -> Option<&VariableValue> {
		self.values.get(&name.to_ascii_lowercase())
	}

	pub fn is_set(
		&self,
		name: &str,
	) -> bool {
		self.get(name).is_some()
	}

	pub fn text(
		&self,
		name: &str,
	) -> String {
		self.get(name).map(VariableValue::as_text).unwrap_or_default()
	}

	pub fn flag(
		&self,
		name: &str,
	) -> bool {
		self.get(name).is_some_and(VariableValue::as_flag)
	}

	pub fn number(
		&self,
		name: &str,
	) -> f32 {
		self.get(name).map_or(0.0, VariableValue::as_number)
	}
}
