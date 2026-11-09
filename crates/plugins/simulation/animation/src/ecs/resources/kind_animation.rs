//! The animation data of one kind of actor.

use pz_data_characters::animsets::{ActionGroup, AnimNode, AnimSet};

/// The action group and the animation set of one kind of actor (`player`, `zombie`, `zombie-crawler`, an animal's name).
#[derive(Debug, Clone)]
pub struct KindAnimation {
	pub group: ActionGroup,
	pub set: AnimSet,
}

impl KindAnimation {
	/// The node of an animation state by its place in the state's list.
	pub fn node(
		&self,
		state: &str,
		index: usize,
	) -> Option<&AnimNode> {
		self.set.state(state)?.nodes.get(index)
	}
}
