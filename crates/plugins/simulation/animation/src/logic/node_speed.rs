//! How fast a node's tracks play (animation-state AS15).

use pz_data_characters::animsets::{AnimNode, NodeSpeed};

use crate::ecs::components::animation_variables::AnimationVariables;

/// The speed of a node when it starts: its `m_SpeedScale` or the value of the variable it names, times a multiplier drawn between the
/// node's two limits. `draw` gives a number from 0 to 1; it is asked only when the limits differ.
///
/// A speed variable that was never set reads as 1 (unconfirmed: the stock sets always give the variables a value before the node plays).
pub fn node_speed(
	node: &AnimNode,
	variables: &AnimationVariables,
	mut draw: impl FnMut() -> f32,
) -> f32 {
	let base = match &node.speed {
		NodeSpeed::Scale(scale) => *scale,
		NodeSpeed::Variable(name) if variables.is_set(name) => variables.number(name),
		NodeSpeed::Variable(_) => 1.0,
	};
	let (low, high) = node.speed_random;
	if low == high {
		return base * low;
	}
	base * (low + (high - low) * draw())
}
