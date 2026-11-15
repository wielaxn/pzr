//! The variables the Lua sets on a character (`setVariable`, and the action animation calls that set them).

/// One value a script gave a character variable.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptVariable {
	Text(String),
	Flag(bool),
}

impl ScriptVariable {
	/// The text `getVariableString` answers: a flag reads as the text `true` or `false` (spec timed-actions TA11).
	pub fn as_text(&self) -> String {
		match self {
			ScriptVariable::Text(text) => text.clone(),
			ScriptVariable::Flag(flag) => flag.to_string(),
		}
	}

	/// Whether the value counts as true: a flag, or the text `true` in any case.
	pub fn as_flag(&self) -> bool {
		match self {
			ScriptVariable::Text(text) => text.eq_ignore_ascii_case("true"),
			ScriptVariable::Flag(flag) => *flag,
		}
	}
}

/// The character variables of the Lua, kept in name order. Names are matched ignoring case. A variable nobody set reads as an empty text and a
/// false flag. The animation plugin reads these as the variables of the state machine's conditions once it is wired to (the action's
/// `IsPerformingAnAction` puts the player's action group into its actions sub-state, spec timed-actions TA11).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterVariables {
	values: Vec<(String, ScriptVariable)>,
}

impl CharacterVariables {
	pub fn set(
		&mut self,
		name: &str,
		value: ScriptVariable,
	) {
		let key = name.to_ascii_lowercase();
		match self.values.binary_search_by(|(held, _)| held.as_str().cmp(&key)) {
			Ok(at) => self.values[at].1 = value,
			Err(at) => self.values.insert(at, (key, value)),
		}
	}

	pub fn set_text(
		&mut self,
		name: &str,
		value: &str,
	) {
		self.set(name, ScriptVariable::Text(value.to_owned()));
	}

	pub fn set_flag(
		&mut self,
		name: &str,
		value: bool,
	) {
		self.set(name, ScriptVariable::Flag(value));
	}

	pub fn clear(
		&mut self,
		name: &str,
	) {
		let key = name.to_ascii_lowercase();
		self.values.retain(|(held, _)| *held != key);
	}

	pub fn get(
		&self,
		name: &str,
	) -> Option<&ScriptVariable> {
		let key = name.to_ascii_lowercase();
		self.values.iter().find(|(held, _)| *held == key).map(|(_, value)| value)
	}

	/// The text of the variable; empty when it was never set.
	pub fn text(
		&self,
		name: &str,
	) -> String {
		self.get(name).map(ScriptVariable::as_text).unwrap_or_default()
	}

	pub fn flag(
		&self,
		name: &str,
	) -> bool {
		self.get(name).is_some_and(ScriptVariable::as_flag)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn names_ignore_case_and_a_flag_reads_as_text() {
		let mut variables = CharacterVariables::default();
		variables.set_flag("IsPerformingAnAction", true);
		assert_eq!(variables.text(&"IsPerformingAnAction".to_ascii_lowercase()), "true");
		assert!(variables.flag("ISPERFORMINGANACTION"));
		variables.set_text("PerformingAction", "Eat");
		assert_eq!(variables.text("performingaction"), "Eat");
		variables.clear("PerformingAction");
		assert_eq!(variables.text("PerformingAction"), "");
		assert!(variables.get("PerformingAction").is_none());
	}

	#[test]
	fn a_text_true_counts_as_a_true_flag() {
		let mut variables = CharacterVariables::default();
		variables.set_text("x", "True");
		assert!(variables.flag("x"));
		variables.set_text("x", "yes");
		assert!(!variables.flag("x"));
	}
}
