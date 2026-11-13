//! A character's stack of engine actions.

use crate::logic::timed_action::ActionId;

/// The actions of a character that are on its stack. The Lua puts exactly one in it at a time and keeps the later ones in its own queue, and
/// starting an action replaces the whole stack, so only the first runs (spec timed-actions TA3; player-interaction PJ1). A character without the
/// component has no action.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActionStack(pub Vec<ActionId>);

impl ActionStack {
	/// The action that runs: the first of the stack.
	pub fn head(&self) -> Option<ActionId> {
		self.0.first().copied()
	}
}
