//! The bites that reached a character's body, for the rules that react to them (the character's bite reaction, spec player-danger DG9).

use pz_entities::hecs::Entity;

use crate::logic::zombie_attack::side::AttackSide;

/// A landed attack that reached a character's body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiteTaken {
	pub victim: Entity,
	pub zombie: Entity,
	/// The side the zombie attacked from; it names the victim's reaction clip.
	pub side: AttackSide,
	/// The zombie is a crawler: its bite sets the crawler's reaction at any side (DG9).
	pub from_crawler: bool,
	/// The attack wounded the body (it was not stopped by the worn clothes, and the roll was above the threshold).
	pub wounded: bool,
}

/// The bites since the reaction rules last took them, in the order they landed.
#[derive(Debug, Default)]
pub struct BitesTaken(Vec<BiteTaken>);

impl BitesTaken {
	pub fn push(
		&mut self,
		bite: BiteTaken,
	) {
		self.0.push(bite);
	}

	/// Takes every bite.
	pub fn take_all(&mut self) -> Vec<BiteTaken> {
		std::mem::take(&mut self.0)
	}
}
