//! The action state machine: which state an actor is in, one evaluation per update (animation-state AS4 to AS6, player-states PS2 to PS6).

use pz_data_characters::animsets::{ActionGroup, ActionState, ActionTransition};

use super::conditions::action_conditions_hold;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::types::ActionMachineState;

/// What changed in one evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActionChange {
	/// The current state before and after, when it changed.
	pub state: Option<(String, String)>,
	/// The list of child states changed.
	pub children_changed: bool,
}

impl ActionChange {
	pub fn any(&self) -> bool {
		self.state.is_some() || self.children_changed
	}
}

/// The layer of the animator that plays a child state, if it plays in one yet: the events a layer reported are seen by the child that plays in it.
pub type LayerOfChild<'a> = &'a dyn Fn(&str) -> Option<usize>;

/// One evaluation (PS2): the current state's transitions, then the child-state transitions it offers, then the children's own. The caller
/// clears the reported events afterwards.
pub fn evaluate(
	machine: &mut ActionMachineState,
	group: &ActionGroup,
	variables: &AnimationVariables,
	events: &ReportedEvents,
	layer_of_child: LayerOfChild<'_>,
) -> ActionChange {
	let mut change = ActionChange::default();
	let before = machine.current.clone();
	let children_before = machine.children.clone();
	let root_events = events.seen_by_layer(0);
	let target = group
		.state(&machine.current)
		.and_then(|state| state_change(machine, state, group, variables, &root_events));
	if let Some(target) = target {
		enter(machine, group, &target);
	}
	add_children(machine, group, variables, &root_events);
	update_children(machine, group, variables, events, layer_of_child);
	if machine.current != before {
		change.state = Some((before, machine.current.clone()));
	}
	change.children_changed = machine.children != children_before;
	change
}

/// PS2 step 1: the first transition that is not a sub-state one whose conditions pass and whose target exists (or that returns to the
/// state before). Returns the state to enter.
fn state_change(
	machine: &mut ActionMachineState,
	state: &ActionState,
	group: &ActionGroup,
	variables: &AnimationVariables,
	events: &ReportedEvents,
) -> Option<String> {
	for transition in state.transitions.iter().filter(|t| !t.as_substate) {
		if !action_conditions_hold(&transition.conditions, variables, events) {
			continue;
		}
		if transition.transition_out && transition.target.is_empty() {
			if let Some(previous) = machine.history.pop() {
				return Some(previous);
			}
			continue;
		}
		if group.state(&transition.target).is_some() {
			machine.remember(state.name.clone());
			return Some(transition.target.clone());
		}
	}
	None
}

/// The machine moves to `target`; the children the new state cannot hold are removed (AS5).
fn enter(
	machine: &mut ActionMachineState,
	group: &ActionGroup,
	target: &str,
) {
	let Some(state) = group.state(target) else {
		return;
	};
	machine.current = state.name.clone();
	machine
		.children
		.retain(|child| group.state(child).is_some_and(|child_state| state.can_hold(child_state)));
}

/// PS2 step 2: each sub-state transition of the current state that passes adds its target as a child when the state can hold it and so can
/// every child that is present (AS26).
fn add_children(
	machine: &mut ActionMachineState,
	group: &ActionGroup,
	variables: &AnimationVariables,
	events: &ReportedEvents,
) {
	let Some(state) = group.state(&machine.current) else {
		return;
	};
	for transition in state.transitions.iter().filter(|t| t.as_substate) {
		let Some(child) = group.state(&transition.target) else {
			continue;
		};
		let already = machine.children.iter().any(|name| name.eq_ignore_ascii_case(&child.name));
		if !already
			&& state.can_hold(child)
			&& children_can_hold(&machine.children, group, child)
			&& action_conditions_hold(&transition.conditions, variables, events)
		{
			machine.children.push(child.name.clone());
		}
	}
}

/// AS26: a child state is refused while a child that cannot hold it is present (the turning states carry the tag `turning` and none of
/// them lists it, so none is inserted while another is present, in the update the other leaves too).
fn children_can_hold(
	children: &[String],
	group: &ActionGroup,
	new_child: &ActionState,
) -> bool {
	children.iter().filter_map(|name| group.state(name)).all(|present| present.can_hold(new_child))
}

/// PS2 step 3: the children's own transitions. A passing "transition out" removes the child; a passing transition to a state the parent
/// can hold replaces the child; one to a state it cannot hold makes that state the parent when it says `forceParent`.
fn update_children(
	machine: &mut ActionMachineState,
	group: &ActionGroup,
	variables: &AnimationVariables,
	events: &ReportedEvents,
	layer_of_child: LayerOfChild<'_>,
) {
	let Some(parent) = group.state(&machine.current).cloned() else {
		return;
	};
	let mut index = 0;
	while index < machine.children.len() {
		let Some(child) = group.state(&machine.children[index]) else {
			machine.children.remove(index);
			continue;
		};
		let child_events = match layer_of_child(&child.name) {
			Some(layer) => events.seen_by_layer(layer),
			None => events.seen_by_actor_only(),
		};
		match child_decision(child, &parent, group, variables, &child_events) {
			ChildDecision::Stay => index += 1,
			ChildDecision::Remove => {
				machine.children.remove(index);
			}
			ChildDecision::Replace(name) => {
				// A state that is a child already is not added twice: the replaced child just goes.
				if machine.children.iter().any(|child| child.eq_ignore_ascii_case(&name)) {
					machine.children.remove(index);
				} else {
					machine.children[index] = name;
					index += 1;
				}
			}
			ChildDecision::MakeParent(name) => {
				machine.remember(machine.current.clone());
				enter(machine, group, &name);
				return;
			}
		}
	}
}

enum ChildDecision {
	Stay,
	Remove,
	Replace(String),
	MakeParent(String),
}

fn child_decision(
	child: &ActionState,
	parent: &ActionState,
	group: &ActionGroup,
	variables: &AnimationVariables,
	events: &ReportedEvents,
) -> ChildDecision {
	for transition in child.transitions.iter().filter(|t| !t.as_substate) {
		if !action_conditions_hold(&transition.conditions, variables, events) {
			continue;
		}
		if transition.transition_out {
			return ChildDecision::Remove;
		}
		if let Some(decision) = child_target_decision(transition, parent, group) {
			return decision;
		}
	}
	ChildDecision::Stay
}

fn child_target_decision(
	transition: &ActionTransition,
	parent: &ActionState,
	group: &ActionGroup,
) -> Option<ChildDecision> {
	let target = group.state(&transition.target)?;
	if parent.can_hold(target) {
		return Some(ChildDecision::Replace(target.name.clone()));
	}
	transition.force_parent.then(|| ChildDecision::MakeParent(target.name.clone()))
}
