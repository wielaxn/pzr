//! Animation stage: the animator's layers follow the action state and its child states (animation-state AS8).

use pz_entities::Query;

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::animator::Animator;
use crate::types::Layer;

/// The root layer plays the action state; each child state has a sub-layer, kept in the order of the child list. A sub-layer that loses
/// its state keeps its nodes until they have faded out and is then removed.
pub fn set_animator_layers(mut actors: Query<(&ActionMachine, &mut Animator)>) {
	for (machine, animator) in actors.iter() {
		let wanted: Vec<&str> = std::iter::once(machine.0.current.as_str())
			.chain(machine.0.children.iter().map(String::as_str))
			.collect();
		if animator.layers.len() < wanted.len() {
			animator.layers.resize_with(wanted.len(), Layer::default);
		}
		for (index, layer) in animator.layers.iter_mut().enumerate() {
			layer.state = wanted.get(index).map(|name| (*name).to_owned());
		}
		while animator.layers.len() > 1 && animator.layers.last().is_some_and(Layer::is_finished) {
			animator.layers.pop();
		}
	}
}
