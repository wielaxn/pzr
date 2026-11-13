//! Animation stage: which nodes of its animation state play in each layer of each animator (animation-state AS11).

use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res};

use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::animator::Animator;
use crate::ecs::handoffs::{NodeChoice, NodeChoices};
use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::logic::node_selection::choose_nodes as choose_in_state;

/// While the variable `AnimLocked` is true the active nodes do not change (AS11).
const LOCK_VARIABLE: &str = "AnimLocked";

pub fn choose_nodes(
	library: Res<AnimationLibrary>,
	mut choices: Out<NodeChoices>,
	mut actors: Query<(Entity, &AnimationKind, &Animator, &AnimationVariables)>,
) {
	for (actor, kind, animator, variables) in actors.iter() {
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		let layers: Vec<Vec<usize>> = animator
			.layers
			.iter()
			.map(|layer| {
				let Some(state_name) = layer.state.as_deref() else {
					return Vec::new();
				};
				if variables.flag(LOCK_VARIABLE) {
					return alive_in_state(layer, state_name);
				}
				kind.set
					.state(state_name)
					.map(|state| choose_in_state(&state.nodes, variables))
					.unwrap_or_default()
			})
			.collect();
		choices.0.push(NodeChoice {
			actor,
			layers,
		});
	}
}

/// The nodes of the layer's state that are alive and not leaving: what stays active while the choice is locked.
fn alive_in_state(
	layer: &crate::types::Layer,
	state: &str,
) -> Vec<usize> {
	layer
		.nodes
		.iter()
		.filter(|live| !live.leaving && live.state.eq_ignore_ascii_case(state))
		.map(|live| live.node)
		.collect()
}
