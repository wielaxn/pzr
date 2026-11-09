//! The clip a transition plays between two nodes (animation-state AS14).

use super::node_fade::NodeFade;

/// A transition clip: plays once between a node that leaves and the node that takes over, which waits (is held) until the clip begins
/// to fade out.
#[derive(Debug, Clone, PartialEq)]
pub struct TransitionTrack {
	pub clip: String,
	pub time: f32,
	pub speed: f32,
	/// The node that took over and waits: its animation state and index.
	pub target_state: String,
	pub target_node: usize,
	/// The node that gave way, whose priority and bone weights the clip plays with.
	pub source_state: String,
	pub source_node: usize,
	pub blend_out: f32,
	pub fade: NodeFade,
	pub fading_out: bool,
}

impl TransitionTrack {
	pub fn weight(&self) -> f32 {
		self.fade.weight()
	}
}
