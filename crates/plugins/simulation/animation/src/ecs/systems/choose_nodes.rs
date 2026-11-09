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
		let mut layers: Vec<Vec<usize>> = animator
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
		ensure_a_node_plays(&mut layers, animator, kind);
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

/// The machine is total: an actor whose state has nodes always plays one. When no node passes in any layer (the conditions of the state's
/// nodes exclude each other for the variables the actor has: the run node waits for the turn-around to end, the turn-around state has
/// gone), or the only node that passes is a one-shot clip that has played out, the root layer keeps the nodes it plays or, with none, takes
/// the state's default node (the last of the selection order, the one with the fewest conditions). Without this the actor stood frozen,
/// pose and place, until the keys changed (found with the keys A and D alternated at run).
fn ensure_a_node_plays(
	layers: &mut [Vec<usize>],
	animator: &Animator,
	kind: &crate::ecs::resources::kind_animation::KindAnimation,
) {
	let Some(root) = animator.layers.first() else {
		return;
	};
	if !layers[0].is_empty() || sub_layers_play(layers, animator) || something_still_plays(animator)
	{
		return;
	}
	let Some(state) = root.state.as_deref().and_then(|name| kind.set.state(name)) else {
		return;
	};
	let alive = alive_in_state(root, &state.name);
	layers[0] = if alive.is_empty() {
		state.nodes.len().checked_sub(1).into_iter().collect()
	} else {
		alive
	};
}

/// A node that fades out still shows (above this weight) and has a clip that has not played out: the stock's root layer stands empty
/// while the turn clips of a walk from rest play over the idle node that gives way (trace `anim_turns`).
const STILL_SHOWS_WEIGHT: f32 = 0.05;

fn something_still_plays(animator: &Animator) -> bool {
	animator.layers.iter().flat_map(|layer| &layer.nodes).any(|live| {
		!live.held
			&& live.weight() > STILL_SHOWS_WEIGHT
			&& live.tracks.iter().any(|track| !track.finished)
	})
}

/// Some sub-layer has a chosen node that is still playing: one that is new, or alive with a track that has not played out.
fn sub_layers_play(
	layers: &[Vec<usize>],
	animator: &Animator,
) -> bool {
	animator.layers.iter().enumerate().skip(1).any(|(index, layer)| {
		let Some(state) = layer.state.as_deref() else {
			return false;
		};
		layers.get(index).is_some_and(|chosen| {
			chosen.iter().any(|node| {
				let live = layer.nodes.iter().find(|live| {
					!live.leaving && live.node == *node && live.state.eq_ignore_ascii_case(state)
				});
				live.is_none_or(|live| live.tracks.iter().any(|track| !track.finished))
			})
		})
	})
}
