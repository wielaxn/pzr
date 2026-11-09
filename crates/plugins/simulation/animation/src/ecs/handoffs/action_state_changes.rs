//! Made by `evaluate_action_states`: the actors whose action state or child states changed.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// One change of an actor's action state machine in this tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionStateChange {
	pub actor: Entity,
	/// The state before and after, when the current state changed.
	pub state: Option<(String, String)>,
	/// The child states now.
	pub children: Vec<String>,
}

/// Made by `evaluate_action_states`. Read by plugins that follow a character's state (the Lua `getActionStateName`, the audio); none
/// survives the tick.
#[derive(Debug, Default)]
pub struct ActionStateChanges(pub Vec<ActionStateChange>);

impl Handoff for ActionStateChanges {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
