//! The variables the Lua sets on a character (`setVariable`, and the action animation calls that set them).

/// One value a script gave a character variable.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptVariable {
	Text(String),
	Flag(bool),
	Number(f32),
}

impl ScriptVariable {
	/// The text `getVariableString` answers: a flag reads as the text `true` or `false` (spec timed-actions TA11).
	pub fn as_text(&self) -> String {
		match self {
			ScriptVariable::Text(text) => text.clone(),
			ScriptVariable::Flag(flag) => flag.to_string(),
			ScriptVariable::Number(number) => number.to_string(),
		}
	}

	/// Whether the value counts as true: a flag, or the text `true` in any case.
	pub fn as_flag(&self) -> bool {
		match self {
			ScriptVariable::Text(text) => text.eq_ignore_ascii_case("true"),
			ScriptVariable::Flag(flag) => *flag,
			ScriptVariable::Number(_) => false,
		}
	}

	/// The number the value holds, when it is one.
	pub fn as_number(&self) -> Option<f32> {
		match self {
			ScriptVariable::Number(number) => Some(*number),
			_ => None,
		}
	}
}

/// A variable an action's animation call changed, which the animation follows (spec action-animations AA1).
#[derive(Debug, Clone, PartialEq)]
pub enum ActionVariableChange {
	Set(String, ScriptVariable),
	Clear(String),
}

/// The character variables of the Lua, kept in name order. Names are matched ignoring case. A variable nobody set reads as an empty text and a
/// false flag. The animation plugin reads these as the variables of the state machine's conditions once it is wired to (the action's
/// `IsPerformingAnAction` puts the player's action group into its actions sub-state, spec timed-actions TA11).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterVariables {
	values: Vec<(String, ScriptVariable)>,
	/// The changes the action animation calls made since the animation last took them.
	action_changes: Vec<ActionVariableChange>,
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

	pub fn set_number(
		&mut self,
		name: &str,
		value: f32,
	) {
		self.set(name, ScriptVariable::Number(value));
	}

	/// The number a script gave the variable; none when it was never set or is not a number.
	pub fn number(
		&self,
		name: &str,
	) -> Option<f32> {
		self.get(name).and_then(ScriptVariable::as_number)
	}

	pub fn clear(
		&mut self,
		name: &str,
	) {
		let key = name.to_ascii_lowercase();
		self.values.retain(|(held, _)| *held != key);
	}

	/// `setAnimVariable` of an action: the variable is set and the animation is to follow it.
	pub fn set_for_action(
		&mut self,
		name: &str,
		value: ScriptVariable,
	) {
		self.set(name, value.clone());
		self.action_changes.push(ActionVariableChange::Set(name.to_owned(), value));
	}

	/// `setVariable` of a script: the variable is set and the animation is to follow it, as the animation variable of the same name.
	pub fn set_followed(
		&mut self,
		name: &str,
		value: ScriptVariable,
	) {
		self.set(name, value.clone());
		self.action_changes.push(ActionVariableChange::Set(name.to_owned(), value));
	}

	/// `clearVariable` of a script: the variable is cleared and the animation is to follow it.
	pub fn clear_followed(
		&mut self,
		name: &str,
	) {
		self.clear(name);
		self.action_changes.push(ActionVariableChange::Clear(name.to_owned()));
	}

	/// An action's variable cleared when the action ends: the animation is to follow it.
	pub fn clear_for_action(
		&mut self,
		name: &str,
	) {
		self.clear(name);
		self.action_changes.push(ActionVariableChange::Clear(name.to_owned()));
	}

	/// The changes the actions' animation calls made since the last call, in order; the animation applies them to its own variables.
	pub fn take_action_changes(&mut self) -> Vec<ActionVariableChange> {
		std::mem::take(&mut self.action_changes)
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
	fn the_changes_of_the_actions_animation_calls_are_handed_over_once_in_order() {
		let mut variables = CharacterVariables::default();
		variables.set_for_action("PerformingAction", ScriptVariable::Text("Eat".to_owned()));
		variables.set_text("Other", "x");
		variables.clear_for_action("PerformingAction");
		assert_eq!(
			variables.take_action_changes(),
			vec![
				ActionVariableChange::Set(
					"PerformingAction".to_owned(),
					ScriptVariable::Text("Eat".to_owned())
				),
				ActionVariableChange::Clear("PerformingAction".to_owned()),
			]
		);
		assert!(variables.take_action_changes().is_empty());
		assert_eq!(
			variables.text("other"),
			"x",
			"a variable the Lua set itself is not an action's"
		);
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
