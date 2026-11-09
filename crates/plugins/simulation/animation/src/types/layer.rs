//! One layer of an animator: the root layer plays the action state, each child state has a sub-layer (animation-state AS8).

use super::live_node::LiveNode;
use super::transition_track::TransitionTrack;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layer {
	/// The animation state this layer plays; `None` when the layer has lost its state and only lets its nodes fade out.
	pub state: Option<String>,
	pub nodes: Vec<LiveNode>,
	pub transitions: Vec<TransitionTrack>,
	/// The "no condition passes" signal went out and no node has passed since (animation-state AS11).
	pub signalled_no_node: bool,
	/// The state the layer played at its last update.
	pub last_state: Option<String>,
}

impl Layer {
	pub fn playing(state: &str) -> Layer {
		Layer {
			state: Some(state.to_owned()),
			..Layer::default()
		}
	}

	/// The layer's state is another one than at the last update while nodes of the old state still play: the stock's reused sub-layer
	/// starts the new state's nodes one update later (the turn clips of a walk begin the update after the child state `turning` gives way
	/// to `turningMovement180`: trace `anim_turns`).
	pub fn changes_state_over_playing_nodes(&self) -> bool {
		match (&self.state, &self.last_state) {
			(Some(now), Some(before)) => {
				!now.eq_ignore_ascii_case(before) && self.nodes.iter().any(|live| !live.leaving)
			}
			_ => false,
		}
	}

	/// A layer with no state, no node and no transition left is removed.
	pub fn is_finished(&self) -> bool {
		self.state.is_none() && self.nodes.is_empty() && self.transitions.is_empty()
	}
}
