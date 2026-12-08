//! How many zombies lunge, attack and eat at each target (spec `sim/zombie-crowd.md` CR5, CR7).
//!
//! The counts of one update are taken from the states the zombies were in at its start, so the zombies of a ring see the same crowd whatever
//! the order they are met in; the eaters are counted again as zombies begin to eat, so that no more than the cap start in one update.

use std::collections::HashMap;

use pz_entities::hecs::Entity;

use super::state::FightState;

/// The zombies at one target.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct AtTarget {
	attackers: u32,
	eaters: u32,
}

/// The counts for every target that has zombies in the fight.
#[derive(Debug, Default)]
pub struct CrowdCensus {
	targets: HashMap<Entity, AtTarget>,
}

impl CrowdCensus {
	/// Counts a zombie that is in `state` at `target`.
	pub fn record(
		&mut self,
		target: Entity,
		state: FightState,
	) {
		let counts = self.targets.entry(target).or_default();
		match state {
			FightState::Lunging {
				..
			}
			| FightState::Attacking {
				..
			}
			| FightState::Recovering {
				..
			} => counts.attackers += 1,
			FightState::Eating {
				..
			} => counts.eaters += 1,
			_ => {}
		}
	}

	/// The zombies lunging, attacking or turning for another attack at `target`.
	pub fn attackers(
		&self,
		target: Entity,
	) -> u32 {
		self.targets.get(&target).map_or(0, |counts| counts.attackers)
	}

	/// The zombies eating the body of `target`.
	pub fn eaters(
		&self,
		target: Entity,
	) -> u32 {
		self.targets.get(&target).map_or(0, |counts| counts.eaters)
	}

	/// A zombie at `target` has begun to eat.
	pub fn note_eating_began(
		&mut self,
		target: Entity,
	) {
		self.targets.entry(target).or_default().eaters += 1;
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::Tick;

	fn target() -> Entity {
		Entity::DANGLING
	}

	#[test]
	fn lunging_attacking_and_turning_zombies_count_as_attackers_and_eating_ones_as_eaters() {
		let mut census = CrowdCensus::default();
		census.record(
			target(),
			FightState::Lunging {
				since: Tick(0),
			},
		);
		census.record(
			target(),
			FightState::Recovering {
				until: Tick(3),
			},
		);
		census.record(
			target(),
			FightState::Eating {
				since: Tick(0),
			},
		);
		census.record(target(), FightState::Free);
		assert_eq!((census.attackers(target()), census.eaters(target())), (2, 1));
		census.note_eating_began(target());
		assert_eq!(census.eaters(target()), 2);
	}
}
