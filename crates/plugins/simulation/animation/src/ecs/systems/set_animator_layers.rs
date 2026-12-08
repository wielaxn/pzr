//! Animation stage: the animator's layers follow the action state and its child states (animation-state AS8).

use pz_entities::Query;

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::animator::Animator;
use crate::logic::layer_slots::sub_layer_states;
use crate::types::Layer;

/// The root layer plays the action state; each child state has a sub-layer slot that it keeps while it is a child (`sub_layer_states`). A sub-layer
/// that loses its state keeps its place and its nodes until they have faded out and is then removed, wherever it lies.
pub fn set_animator_layers(mut actors: Query<(&ActionMachine, &mut Animator)>) {
	for (machine, animator) in actors.iter() {
		if animator.layers.is_empty() {
			animator.layers.push(Layer::default());
		}
		animator.layers[0].state = Some(machine.0.current.clone());
		let current: Vec<Option<String>> =
			animator.layers[1..].iter().map(|layer| layer.state.clone()).collect();
		let children: Vec<&str> = machine.0.children.iter().map(String::as_str).collect();
		let wanted = sub_layer_states(&current, &children);
		if animator.layers.len() < wanted.len() + 1 {
			animator.layers.resize_with(wanted.len() + 1, Layer::default);
		}
		for (layer, state) in animator.layers[1..].iter_mut().zip(wanted) {
			layer.state = state;
		}
		remove_finished_sub_layers(animator);
	}
}

/// A sub-layer with no state, no node and no transition left is removed; the layers after it move up.
fn remove_finished_sub_layers(animator: &mut Animator) {
	let mut index = 1;
	while index < animator.layers.len() {
		if animator.layers[index].is_finished() {
			animator.layers.remove(index);
		} else {
			index += 1;
		}
	}
}
