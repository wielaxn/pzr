//! One layer of an animator: the root layer plays the action state, each child state has a sub-layer (animation-state AS8).

use super::live_node::LiveNode;
use super::transition_track::TransitionTrack;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layer {
	/// The animation state this layer plays; `None` when the layer has lost its state and only lets its nodes fade out.
	pub state: Option<String>,
	pub nodes: Vec<LiveNode>,
	pub transitions: Vec<TransitionTrack>,
	/// How many nodes the layer has made: the id of the next one.
	pub nodes_made: u32,
	/// The "no condition passes" signal went out and no node has passed since (animation-state AS11).
	pub signalled_no_node: bool,
}

impl Layer {
	pub fn playing(state: &str) -> Layer {
		Layer {
			state: Some(state.to_owned()),
			..Layer::default()
		}
	}

	/// A layer with no state, no node and no transition left is removed.
	pub fn is_finished(&self) -> bool {
		self.state.is_none() && self.nodes.is_empty() && self.transitions.is_empty()
	}
}
