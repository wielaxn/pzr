//! Made by `accept_attack_presses`: the players whose press of the attack button or the shove key this update starts an attack.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// What the player pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressedKey {
	/// The attack button while aiming: a swing with the weapon in the hands.
	Attack,
	/// The shove key: a shove with the bare hands, or a stomp at a zombie on the floor.
	Shove,
}

/// A press the machine takes in this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcceptedPress {
	pub player: Entity,
	pub key: PressedKey,
}

/// The presses accepted in this tick. `start_melee_swings` rolls each one's attack; none survives the tick.
#[derive(Debug, Default)]
pub struct AttackPresses(pub Vec<AcceptedPress>);

impl Handoff for AttackPresses {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
