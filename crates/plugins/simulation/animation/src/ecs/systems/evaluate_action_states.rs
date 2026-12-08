//! Animation stage: each actor's action state machine runs once (animation-state AS4 to AS6).

use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res};

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::animator::Animator;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::ecs::handoffs::{ActionStateChange, ActionStateChanges};
use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::logic::action_machine::evaluate;

type MachineParts<'a> = (
	Entity,
	&'a AnimationKind,
	&'a mut ActionMachine,
	&'a AnimationVariables,
	&'a mut ReportedEvents,
	Option<&'a Animator>,
);

/// Evaluates the machine of every actor whose kind the library has, then clears the events it was told about (player-states PS5).
pub fn evaluate_action_states(
	library: Res<AnimationLibrary>,
	mut changes: Out<ActionStateChanges>,
	mut actors: Query<MachineParts<'_>>,
) {
	for (actor, kind, machine, variables, events, animator) in actors.iter() {
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		let layer_of_child = |state: &str| animator.and_then(|animator| layer_playing(animator, state));
		let change = evaluate(&mut machine.0, &kind.group, variables, events, &layer_of_child);
		events.clear();
		if change.any() {
			changes.0.push(ActionStateChange {
				actor,
				state: change.state,
				children: machine.0.children.clone(),
			});
		}
	}
}

/// The sub-layer that plays `state`.
fn layer_playing(
	animator: &Animator,
	state: &str,
) -> Option<usize> {
	let mut sub_layers = animator.layers.iter().enumerate().skip(1);
	sub_layers
		.find(|(_, layer)| layer.state.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(state)))
		.map(|(index, _)| index)
}
