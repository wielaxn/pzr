//! Animation stage: the events of the playing nodes fire (animation-state AS19 to AS21).

use pz_entities::{In, Out, Query, Res};

use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::ecs::handoffs::{FiredEvents, TrackSteps};
use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::ecs::resources::clip_store::ClipStore;
use crate::logic::melee_press::in_an_attack_state;
use crate::logic::node_events::{events_fired, variable_assignment};
use crate::types::AnimationEvent;

const SET_VARIABLE: &str = "SetVariable";
const FLAG_WHILE_ALIVE: &str = "FlagWhileAlive";

/// The machine's event for the clip of the active node coming to its end (player-states PS10, PS11; player-traversal TV28, TV36): the
/// knocked-down, get-up, collision and bump states leave on it.
const ACTIVE_ANIM_FINISHING: &str = "ActiveAnimFinishing";

/// The layer whose node is the character's active animation.
const ACTIVE_LAYER: usize = 0;

/// `SetVariable` sets a variable; `FlagWhileAlive` is held by `hold_flags_while_alive`; every other event is announced to the other plugins
/// and reported to the actor for the `eventOccurred` conditions of its action states (AS20). The clip of the active node (layer 0, not
/// looping) coming to its end, or to the point where an early-fading node starts to fade, reports `ActiveAnimFinishing`; so does the swing and
/// shot of an attack, whose state is a sub-layer (its transition out lists the event; QUESTIONS sim.player.traversal.finish.001).
pub fn fire_node_events(
	steps: In<TrackSteps>,
	library: Res<AnimationLibrary>,
	clips: Res<ClipStore>,
	mut fired: Out<FiredEvents>,
	mut actors: Query<(&AnimationKind, &mut AnimationVariables, &mut ReportedEvents)>,
) {
	for actor_steps in &steps.0 {
		let mut view = actors.view();
		let Some((kind, variables, reported)) = view.get_mut(actor_steps.actor) else {
			continue;
		};
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		for step in &actor_steps.steps {
			let Some(node) = kind.node(&step.state, step.node) else {
				continue;
			};
			let duration = clips.duration(&step.clip).unwrap_or(0.0);
			if (step.layer == ACTIVE_LAYER || in_an_attack_state(&step.state, &[]))
				&& step.primary
				&& !step.leaving
				&& step.end_reached
				&& !node.looped
			{
				reported.report(ACTIVE_ANIM_FINISHING);
			}
			for event in events_fired(&node.events, step, duration) {
				match event.name.as_str() {
					SET_VARIABLE => {
						if let Some((name, value)) = variable_assignment(&event.parameter) {
							variables.set(&name, value);
						}
					}
					FLAG_WHILE_ALIVE => {}
					_ => {
						reported.report(&event.name);
						fired.0.push(AnimationEvent {
							actor: actor_steps.actor,
							name: event.name.clone(),
							parameter: event.parameter.clone(),
							node: node.name.clone(),
						});
					}
				}
			}
		}
	}
}
