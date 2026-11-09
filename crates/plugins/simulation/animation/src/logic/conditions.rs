//! Whether the conditions of a transition or a node pass (animation-state AS6, AS11).

use std::cmp::Ordering;

use pz_data_characters::animsets::{ActionCondition, CompareOp, NodeCondition, NodeConditionKind};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::types::{VariableValue, parse_number};

/// AS6: every condition of an action transition must pass.
pub fn action_conditions_hold(
	conditions: &[ActionCondition],
	variables: &AnimationVariables,
	events: &ReportedEvents,
) -> bool {
	conditions.iter().all(|condition| action_condition_holds(condition, variables, events))
}

fn action_condition_holds(
	condition: &ActionCondition,
	variables: &AnimationVariables,
	events: &ReportedEvents,
) -> bool {
	match condition {
		ActionCondition::Flag {
			variable,
			wanted,
		} => variables.flag(variable) == *wanted,
		ActionCondition::Event {
			name,
			wanted,
		} => events.has(name) == *wanted,
		ActionCondition::Compare {
			variable,
			op,
			literal,
		} => compare(variables, variable, *op, literal),
		// pzr:dev D098 a Lua condition and an unreadable condition never pass; the call into Lua is not built (the stock player and zombie groups have none)
		ActionCondition::Lua {
			..
		}
		| ActionCondition::Unknown {
			..
		} => false,
	}
}

/// AS6: both sides numbers compare as numbers; a flag against `true`/`yes`/`false`/`no` compares as flags; anything else compares as text
/// (ignoring case; an unset variable is the empty text).
fn compare(
	variables: &AnimationVariables,
	variable: &str,
	op: CompareOp,
	literal: &str,
) -> bool {
	let literal = literal.trim().trim_matches('"');
	let value = variables.get(variable);
	if let (Some(left), Some(right)) = (value.and_then(number_of), parse_number(literal)) {
		return holds(op, left.total_cmp(&right));
	}
	if let Some(wanted) = flag_literal(literal).filter(|_| value.is_none_or(is_flag_like)) {
		let flag = value.is_some_and(VariableValue::as_flag);
		return holds(op, flag.cmp(&wanted));
	}
	let left = variables.text(variable).to_ascii_lowercase();
	holds(op, left.as_str().cmp(&literal.to_ascii_lowercase()))
}

fn number_of(value: &VariableValue) -> Option<f32> {
	match value {
		VariableValue::Number(number) => Some(*number),
		VariableValue::Text(text) => parse_number(text),
		VariableValue::Flag(_) => None,
	}
}

fn is_flag_like(value: &VariableValue) -> bool {
	match value {
		VariableValue::Flag(_) => true,
		VariableValue::Text(text) => flag_literal(text).is_some(),
		VariableValue::Number(_) => false,
	}
}

fn flag_literal(text: &str) -> Option<bool> {
	match text.trim().to_ascii_lowercase().as_str() {
		"true" | "yes" => Some(true),
		"false" | "no" => Some(false),
		_ => None,
	}
}

fn holds(
	op: CompareOp,
	ordering: Ordering,
) -> bool {
	match op {
		CompareOp::Equal => ordering == Ordering::Equal,
		CompareOp::NotEqual => ordering != Ordering::Equal,
		CompareOp::Less => ordering == Ordering::Less,
		CompareOp::Greater => ordering == Ordering::Greater,
		CompareOp::LessEqual => ordering != Ordering::Greater,
		CompareOp::GreaterEqual => ordering != Ordering::Less,
	}
}

/// The names that stand for the nodes in the value of a node condition: `$this`, `$source` (transitions) and `$target` (transitions).
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeNames<'a> {
	pub this: &'a str,
	pub source: &'a str,
	pub target: &'a str,
}

/// AS11: the conditions split into groups at the `OR` entries; the node passes when any group passes (every test in it passes). No
/// conditions pass.
pub fn node_conditions_hold(
	conditions: &[NodeCondition],
	variables: &AnimationVariables,
	names: &NodeNames<'_>,
) -> bool {
	let mut groups = conditions
		.split(|condition| condition.kind == NodeConditionKind::Or)
		.filter(|group| !group.is_empty())
		.peekable();
	if groups.peek().is_none() {
		return true;
	}
	groups.any(|group| {
		group.iter().all(|condition| node_condition_holds(condition, variables, names))
	})
}

fn node_condition_holds(
	condition: &NodeCondition,
	variables: &AnimationVariables,
	names: &NodeNames<'_>,
) -> bool {
	let wanted = substitute(&condition.value, names);
	let variable = condition.variable.as_str();
	match condition.kind {
		NodeConditionKind::Text => variables.text(variable).eq_ignore_ascii_case(&wanted),
		NodeConditionKind::TextNotEqual => !variables.text(variable).eq_ignore_ascii_case(&wanted),
		NodeConditionKind::Flag => {
			variables.flag(variable) == wanted.trim().eq_ignore_ascii_case("true")
		}
		NodeConditionKind::Or => true,
		numeric => numeric_condition_holds(numeric, variables, variable, &wanted),
	}
}

/// Every numeric test fails when the variable does not exist.
fn numeric_condition_holds(
	kind: NodeConditionKind,
	variables: &AnimationVariables,
	variable: &str,
	wanted: &str,
) -> bool {
	let (Some(value), Some(limit)) =
		(variables.get(variable).map(VariableValue::as_number), parse_number(wanted))
	else {
		return false;
	};
	match kind {
		NodeConditionKind::NumberEqual => value == limit,
		NodeConditionKind::NumberNotEqual => value != limit,
		NodeConditionKind::NumberLess => value < limit,
		NodeConditionKind::NumberGreater => value > limit,
		NodeConditionKind::AbsLess => value.abs() < limit,
		NodeConditionKind::AbsGreater => value.abs() > limit,
		_ => false,
	}
}

fn substitute(
	value: &str,
	names: &NodeNames<'_>,
) -> String {
	value
		.replace("$this", names.this)
		.replace("$source", names.source)
		.replace("$target", names.target)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn flag(
		variable: &str,
		wanted: bool,
	) -> ActionCondition {
		ActionCondition::Flag {
			variable: variable.into(),
			wanted,
		}
	}

	fn node_condition(
		variable: &str,
		kind: NodeConditionKind,
		value: &str,
	) -> NodeCondition {
		NodeCondition {
			variable: variable.into(),
			kind,
			value: value.into(),
		}
	}

	#[test]
	fn flags_follow_the_variable_and_an_unset_one_is_false() {
		let mut variables = AnimationVariables::default();
		let events = ReportedEvents::default();
		assert!(action_conditions_hold(&[flag("isMoving", false)], &variables, &events));
		variables.set_flag("ISMOVING", true);
		assert!(action_conditions_hold(&[flag("isMoving", true)], &variables, &events));
		assert!(!action_conditions_hold(
			&[flag("isMoving", true), flag("aim", true)],
			&variables,
			&events
		));
	}

	#[test]
	fn events_hold_until_the_machine_clears_them() {
		let variables = AnimationVariables::default();
		let mut events = ReportedEvents::default();
		let wanted = ActionCondition::Event {
			name: "EventClimbFence".into(),
			wanted: true,
		};
		assert!(!action_conditions_hold(std::slice::from_ref(&wanted), &variables, &events));
		events.report("eventclimbfence");
		assert!(action_conditions_hold(&[wanted], &variables, &events));
	}

	#[test]
	fn compares_use_numbers_flags_and_text_as_the_spec_says() {
		let mut variables = AnimationVariables::default();
		variables.set_number("bearing", -120.0);
		variables.set_text("Weapon", "Firearm");
		let compare = |variable: &str, op, literal: &str| ActionCondition::Compare {
			variable: variable.into(),
			op,
			literal: literal.into(),
		};
		let events = ReportedEvents::default();
		assert!(action_conditions_hold(
			&[compare("bearing", CompareOp::LessEqual, "-90.0000")],
			&variables,
			&events
		));
		assert!(action_conditions_hold(
			&[compare("Weapon", CompareOp::Equal, "firearm")],
			&variables,
			&events
		));
		assert!(action_conditions_hold(
			&[compare("Weapon", CompareOp::NotEqual, "")],
			&variables,
			&events
		));
		assert!(action_conditions_hold(
			&[compare("missing", CompareOp::Equal, "false")],
			&variables,
			&events
		));
		assert!(action_conditions_hold(
			&[compare("missing", CompareOp::Equal, "")],
			&variables,
			&events
		));
	}

	#[test]
	fn a_missing_variable_follows_the_node_condition_rules() {
		let variables = AnimationVariables::default();
		let names = NodeNames::default();
		let passes = |condition| node_conditions_hold(&[condition], &variables, &names);
		assert!(passes(node_condition("Weapon", NodeConditionKind::Text, "")));
		assert!(!passes(node_condition("Weapon", NodeConditionKind::TextNotEqual, "")));
		assert!(passes(node_condition("isMoving", NodeConditionKind::Flag, "false")));
		assert!(!passes(node_condition("walkinjury", NodeConditionKind::NumberEqual, "0")));
		assert!(!passes(node_condition("walkinjury", NodeConditionKind::NumberNotEqual, "0")));
	}

	#[test]
	fn or_splits_the_conditions_into_groups() {
		let mut variables = AnimationVariables::default();
		variables.set_flag("encumbered", true);
		let conditions = [
			node_condition("aim", NodeConditionKind::Flag, "true"),
			node_condition("", NodeConditionKind::Or, ""),
			node_condition("encumbered", NodeConditionKind::Flag, "true"),
		];
		assert!(node_conditions_hold(&conditions, &variables, &NodeNames::default()));
		variables.set_flag("encumbered", false);
		assert!(!node_conditions_hold(&conditions, &variables, &NodeNames::default()));
	}

	#[test]
	fn this_and_target_stand_for_node_names() {
		let mut variables = AnimationVariables::default();
		variables.set_text("lastnode", "walk");
		let names = NodeNames {
			this: "walk",
			source: "",
			target: "run",
		};
		assert!(node_conditions_hold(
			&[node_condition("lastNode", NodeConditionKind::Text, "$this")],
			&variables,
			&names
		));
		assert!(!node_conditions_hold(
			&[node_condition("lastNode", NodeConditionKind::Text, "$target")],
			&variables,
			&names
		));
	}

	#[test]
	fn absolute_value_tests_ignore_the_sign() {
		let mut variables = AnimationVariables::default();
		variables.set_number("turn", -70.0);
		let names = NodeNames::default();
		assert!(node_conditions_hold(
			&[node_condition("turn", NodeConditionKind::AbsGreater, "65")],
			&variables,
			&names
		));
		assert!(!node_conditions_hold(
			&[node_condition("turn", NodeConditionKind::NumberGreater, "65")],
			&variables,
			&names
		));
	}
}
