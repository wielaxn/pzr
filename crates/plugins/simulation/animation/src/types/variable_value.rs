//! The value of one animation variable.

/// The value of an animation variable: a flag, a number or a text. Variables are read as any of the three (see `AnimationVariables`).
#[derive(Debug, Clone, PartialEq)]
pub enum VariableValue {
	Flag(bool),
	Number(f32),
	Text(String),
}

impl VariableValue {
	/// The value as text: flags as `true` and `false`, numbers in their shortest form.
	pub fn as_text(&self) -> String {
		match self {
			VariableValue::Flag(flag) => flag.to_string(),
			VariableValue::Number(number) => number.to_string(),
			VariableValue::Text(text) => text.clone(),
		}
	}

	/// The value as a flag: a number is true when it is not zero, a text when it reads `true` (ignoring case).
	pub fn as_flag(&self) -> bool {
		match self {
			VariableValue::Flag(flag) => *flag,
			VariableValue::Number(number) => *number != 0.0,
			VariableValue::Text(text) => text.trim().eq_ignore_ascii_case("true"),
		}
	}

	/// The value as a number: a flag is 1 or 0, a text that is not a number is 0.
	pub fn as_number(&self) -> f32 {
		match self {
			VariableValue::Flag(flag) => f32::from(u8::from(*flag)),
			VariableValue::Number(number) => *number,
			VariableValue::Text(text) => parse_number(text).unwrap_or(0.0),
		}
	}
}

/// A number written the way the data writes it: a comma in the digits is skipped (animation-state AS6).
pub fn parse_number(text: &str) -> Option<f32> {
	let cleaned: String = text.trim().chars().filter(|c| *c != ',').collect();
	cleaned.parse::<f32>().ok().filter(|value| value.is_finite())
}
