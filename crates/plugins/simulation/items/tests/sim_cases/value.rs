//! Values the scenario steps pass around and the reads they produce.

use pz_items::fluids::FluidId;
use pz_items::inventory::{ContainerId, ItemId};
use serde_json::Value as Json;

/// What a name or an argument can hold during a scenario.
#[derive(Debug, Clone)]
pub enum Value {
	Nil,
	Bool(bool),
	Number(f64),
	Text(String),
	/// A Lua enum-like value such as `CharacterTrait.ORGANIZED`.
	Enum(String),
	Item(ItemId),
	Container(ContainerId),
	/// The scenario player.
	Character,
	/// The player's trait list.
	Traits,
	/// The list `getItems` returns, of one container.
	ItemList(ContainerId),
	Fluid(FluidId),
	/// A fluid container, by position in the world's list.
	Tank(usize),
	Colour([f32; 3]),
}

impl Value {
	pub fn float(value: f32) -> Value {
		Value::Number(f64::from(value))
	}

	pub fn int(value: i32) -> Value {
		Value::Number(f64::from(value))
	}

	pub fn as_f64(&self) -> Result<f64, String> {
		match self {
			Value::Number(number) => Ok(*number),
			other => Err(format!("expected a number, got {other:?}")),
		}
	}

	pub fn as_f32(&self) -> Result<f32, String> {
		self.as_f64().map(|number| number as f32)
	}

	/// A whole number argument.
	pub fn as_i32(&self) -> Result<i32, String> {
		let number = self.as_f64()?;
		if number.fract() != 0.0 {
			return Err(format!("expected a whole number, got {number}"));
		}
		Ok(number as i32)
	}

	pub fn as_bool(&self) -> Result<bool, String> {
		match self {
			Value::Bool(flag) => Ok(*flag),
			other => Err(format!("expected a boolean, got {other:?}")),
		}
	}

	pub fn as_item(&self) -> Result<ItemId, String> {
		match self {
			Value::Item(item) => Ok(*item),
			other => Err(format!("expected an item, got {other:?}")),
		}
	}

	pub fn as_fluid(&self) -> Result<FluidId, String> {
		match self {
			Value::Fluid(fluid) => Ok(*fluid),
			other => Err(format!("expected a fluid, got {other:?}")),
		}
	}

	pub fn as_tank(&self) -> Result<usize, String> {
		match self {
			Value::Tank(index) => Ok(*index),
			other => Err(format!("expected a fluid container, got {other:?}")),
		}
	}
}

/// Turns a JSON literal of a scenario into a value.
pub fn literal(json: &Json) -> Result<Value, String> {
	match json {
		Json::Bool(flag) => Ok(Value::Bool(*flag)),
		Json::Number(number) => Ok(Value::Number(number.as_f64().unwrap_or(f64::NAN))),
		Json::String(text) => Ok(Value::Text(text.clone())),
		Json::Null => Ok(Value::Nil),
		other => Err(format!("unsupported literal {other}")),
	}
}

/// Whether a value we read equals the oracle's: booleans, text and nil exactly, numbers as 32-bit floats.
pub fn same_as_oracle(
	ours: &Value,
	oracle: &Json,
) -> bool {
	match (ours, oracle) {
		(Value::Nil, Json::Null) => true,
		(Value::Bool(a), Json::Bool(b)) => a == b,
		(Value::Text(a), Json::String(b)) => a == b,
		(Value::Number(a), Json::Number(b)) => {
			b.as_f64().is_some_and(|b| (*a as f32) == (b as f32))
		}
		_ => false,
	}
}
