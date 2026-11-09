//! Animation stage: the flags of `FlagWhileAlive` events stay true as long as a node holding them lives (animation-state AS20).

use pz_entities::{Query, Res};

use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::animator::Animator;
use crate::ecs::resources::animation_library::AnimationLibrary;

const FLAG_WHILE_ALIVE: &str = "FlagWhileAlive";

pub fn hold_flags_while_alive(
	library: Res<AnimationLibrary>,
	mut actors: Query<(&AnimationKind, &mut Animator, &mut AnimationVariables)>,
) {
	for (kind, animator, variables) in actors.iter() {
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		let mut held: Vec<String> = Vec::new();
		for live in animator.layers.iter().flat_map(|layer| &layer.nodes) {
			let Some(node) = kind.node(&live.state, live.node) else {
				continue;
			};
			for event in node.events.iter().filter(|event| event.name == FLAG_WHILE_ALIVE) {
				if !held.iter().any(|flag| flag.eq_ignore_ascii_case(&event.parameter)) {
					held.push(event.parameter.clone());
				}
			}
		}
		for dropped in animator
			.held_flags
			.iter()
			.filter(|flag| !held.iter().any(|now| now.eq_ignore_ascii_case(flag)))
		{
			variables.set_flag(dropped, false);
		}
		for flag in &held {
			variables.set_flag(flag, true);
		}
		animator.held_flags = held;
	}
}
