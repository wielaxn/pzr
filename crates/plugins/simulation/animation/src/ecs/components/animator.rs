//! The animator of an actor: the layers of live nodes that make its tracks.

use crate::types::Layer;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Animator {
	/// Layer 0 plays the action state, layers 1 and up its child states.
	pub layers: Vec<Layer>,
	/// The flags `FlagWhileAlive` events hold true now (animation-state AS20).
	pub held_flags: Vec<String>,
}
