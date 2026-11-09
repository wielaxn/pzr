//! One transition of an action state (spec `spec/render/animation-state.md` AS4, AS5; `spec/data/anim-sets.md` G1).

use pz_data::text_number::parse_whole;
use pz_data::xml::Element;

use super::action_condition::{ActionCondition, read_conditions};

/// A way out of an action state, with the conditions that must all pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionTransition {
	/// The state it leads to; empty for a `transitionOut` that returns to the state before.
	pub target: String,
	/// The target becomes a child state of the current one instead of replacing it.
	pub as_substate: bool,
	/// A child state's way of leaving: the child is removed, or a normal state returns to its history.
	pub transition_out: bool,
	/// A child state's transition to a state its parent cannot hold makes that state the parent.
	pub force_parent: bool,
	/// Transitions are tried in ascending order of this number (default 0).
	pub condition_priority: i32,
	pub conditions: Vec<ActionCondition>,
}

/// The transitions a `transition` or `transitions` root holds, in file order.
pub(super) fn read_transitions(root: &Element) -> Vec<ActionTransition> {
	if root.tag == "transition" {
		return vec![read_transition(root)];
	}
	root.children
		.iter()
		.filter(|child| child.tag == "transition")
		.map(read_transition)
		.collect()
}

fn read_transition(element: &Element) -> ActionTransition {
	let flag = |tag: &str| element.child(tag).is_some_and(|child| is_true(&child.text));
	ActionTransition {
		target: element
			.child("transitionTo")
			.map(|child| child.text.trim().to_owned())
			.unwrap_or_default(),
		as_substate: flag("asSubstate"),
		transition_out: flag("transitionOut"),
		force_parent: flag("forceParent"),
		condition_priority: element
			.child("conditionPriority")
			.and_then(|child| parse_whole(&child.text))
			.unwrap_or(0) as i32,
		conditions: element
			.children
			.iter()
			.filter(|c| c.tag == "conditions")
			.flat_map(read_conditions)
			.collect(),
	}
}

pub(super) fn is_true(text: &str) -> bool {
	text.trim().eq_ignore_ascii_case("true")
}
