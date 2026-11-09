//! Made by `choose_nodes`: the nodes that pass in each layer of each animator.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// The indices of the nodes that pass in each layer of one actor's animator, in the order of the layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeChoice {
	pub actor: Entity,
	pub layers: Vec<Vec<usize>>,
}

/// Made by `choose_nodes`, read by `update_nodes`; none survives the tick.
#[derive(Debug, Default)]
pub struct NodeChoices(pub Vec<NodeChoice>);

impl Handoff for NodeChoices {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
