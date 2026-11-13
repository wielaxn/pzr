//! The most the twist may be, from the nodes that play (animation-clips AC19).

use crate::ecs::resources::kind_animation::KindAnimation;
use crate::types::Layer;

/// AC19: the value above every layer, in degrees.
const TOP_MAXIMUM_DEGREES: f32 = 70.0;
/// The limit of a node that names none, and the value the bottom layer gives to the weight no node of it uses (measured: while the node that
/// takes over is held behind a transition clip and the old one has faded out, the maximum stays 15 degrees).
const DEFAULT_MAXIMUM_DEGREES: f32 = 15.0;
/// A node weight at or under this counts as not playing.
const NEGLIGIBLE_WEIGHT: f32 = 0.001;

/// AC19: the maximum twist in radians. Each layer's value is the blend of its live nodes' limits, from the last node with a budget of 1 (the
/// weight no node uses falls to the value of the layer below, which is 70 degrees at the top), each node's limit held to that value below it;
/// the value of the topmost layer is the answer. The nodes of the aim and strafe states measure 15 degrees (the sub-layer is held to the
/// layer below) and 45 degrees for the standing aim.
pub fn maximum_twist(
	layers: &[Layer],
	kind: &KindAnimation,
) -> f32 {
	let mut below = TOP_MAXIMUM_DEGREES;
	for (index, layer) in layers.iter().enumerate() {
		let unused_weight_value = if index == 0 {
			DEFAULT_MAXIMUM_DEGREES.min(below)
		} else {
			below
		};
		below = layer_maximum(layer, kind, below, unused_weight_value);
	}
	below.to_radians()
}

fn layer_maximum(
	layer: &Layer,
	kind: &KindAnimation,
	below: f32,
	unused_weight_value: f32,
) -> f32 {
	let mut budget = 1.0f32;
	let mut value = 0.0;
	for live in layer.nodes.iter().rev().filter(|live| live.weight() > NEGLIGIBLE_WEIGHT) {
		let Some(node) = kind.node(&live.state, live.node) else {
			continue;
		};
		let share = live.weight().min(budget);
		budget = (budget - live.weight()).max(0.0);
		value += share * node.max_torso_twist.min(below);
	}
	value + budget * unused_weight_value
}
