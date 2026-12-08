//! Animation stage: the variables a timed action sets with its animation calls become animation variables (spec action-animations AA1, AA2), so that
//! `IsPerformingAnAction` can put the action group into its actions sub-state and `PerformingAction` and the action's other variables choose the node.

use pz_actors::{ActionVariableChange, CharacterVariables, ScriptVariable};
use pz_entities::Query;

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::types::VariableValue;

/// A variable the Lua set as text, a flag or a number, as the animation's own value.
fn animation_value(value: ScriptVariable) -> VariableValue {
	match value {
		ScriptVariable::Text(text) => VariableValue::Text(text),
		ScriptVariable::Flag(flag) => VariableValue::Flag(flag),
		ScriptVariable::Number(number) => VariableValue::Number(number),
	}
}

/// Applies the changes of the actions' animation calls made since the last update, in the order the calls were made.
pub fn follow_action_variables(
	mut characters: Query<(&mut CharacterVariables, &mut AnimationVariables)>
) {
	for (script, animation) in characters.iter() {
		for change in script.take_action_changes() {
			match change {
				ActionVariableChange::Set(name, value) => {
					animation.set(&name, animation_value(value))
				}
				ActionVariableChange::Clear(name) => animation.clear(&name),
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_set_and_a_clear_reach_the_animation_variables_in_order() {
		let mut script = CharacterVariables::default();
		let mut animation = AnimationVariables::default();
		script.set_for_action("PerformingAction", ScriptVariable::Text("Eat".to_owned()));
		script.set_for_action("IsPerformingAnAction", ScriptVariable::Flag(true));
		for change in script.take_action_changes() {
			if let ActionVariableChange::Set(name, value) = change {
				animation.set(&name, animation_value(value));
			}
		}
		assert_eq!(animation.text("performingaction"), "Eat");
		assert!(animation.flag("IsPerformingAnAction"));
	}
}
