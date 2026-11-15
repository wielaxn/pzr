//! Values the scenario steps pass around and the reads they produce, and the comparison with the oracle's reads.

use pz_actors::body_parts::BodyPart;
use pz_items::FluidTankId;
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
	Player,
	/// The player's statistics (`getStats`).
	Stats,
	/// The player's experience (`getXp`).
	Experience,
	/// The player's moodles.
	Moodles,
	/// The player's trait list.
	Traits,
	/// The list `getItems` returns, of one container.
	ItemList(ContainerId),
	Fluid(FluidId),
	/// The fluid container an item holds.
	ItemFluids(ItemId),
	/// A free-standing fluid container.
	Tank(FluidTankId),
	Colour([f32; 3]),
	/// The player's body damage object (`getBodyDamage`).
	BodyDamage,
	/// The player's nutrition (`getNutrition`).
	Nutrition,
	/// One of the player's body parts.
	BodyPart(BodyPart),
	/// The combat configuration (`getCombatConfig`).
	CombatConfig,
	/// The world cell (`getCell`); only a zombie is made in it.
	Cell,
	/// A zombie object made in a script and not placed in the world, by its place in the run's list.
	Zombie(usize),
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

	pub fn as_tank(&self) -> Result<FluidTankId, String> {
		match self {
			Value::Tank(tank) => Ok(*tank),
			other => Err(format!("expected a fluid container, got {other:?}")),
		}
	}

	/// The name of an enum value, for calls that take `Class.MEMBER`.
	pub fn enum_name(&self) -> Result<&str, String> {
		match self {
			Value::Enum(name) => Ok(name),
			other => Err(format!("expected an enum value, got {other:?}")),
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

/// How close a number read must be (spec scenario-format "Reads": 32-bit floats unless the case gives a tolerance).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tolerance {
	/// Equal as 32-bit floats.
	Float32,
	/// Within an absolute amount (`tol`).
	Absolute(f64),
	/// Within a share of the larger magnitude (`rtol` of this read).
	Relative(f64),
}

/// Whether a value we read equals the oracle's: booleans, text and nil exactly, numbers by the tolerance.
pub fn same_as_oracle(
	ours: &Value,
	oracle: &Json,
	tolerance: Tolerance,
) -> bool {
	match (ours, oracle) {
		(Value::Nil, Json::Null) => true,
		(Value::Bool(a), Json::Bool(b)) => a == b,
		(Value::Text(a), Json::String(b)) => a == b,
		(Value::Number(a), Json::String(b)) if b == "nan" => a.is_nan(),
		(Value::Number(a), Json::Number(b)) => {
			b.as_f64().is_some_and(|b| numbers_agree(*a, b, tolerance))
		}
		_ => false,
	}
}

fn numbers_agree(
	ours: f64,
	theirs: f64,
	tolerance: Tolerance,
) -> bool {
	match tolerance {
		Tolerance::Float32 => ours as f32 == theirs as f32,
		Tolerance::Absolute(limit) => (ours - theirs).abs() <= limit,
		Tolerance::Relative(share) => (ours - theirs).abs() <= share * ours.abs().max(theirs.abs()),
	}
}
