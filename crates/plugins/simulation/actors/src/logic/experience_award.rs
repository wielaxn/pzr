//! The rules the game puts in front of and behind an experience addition: asleep, the Fitness nutrition gate, the protein factors of Strength, the levels
//! an addition crosses and the Fitness statistic (spec `sim/weapon-melee.md` WM19).

use super::perks::Perk;

/// spec: weapon.melee.xp.001: Fitness at or above this level is shut out by the heavy and the starved traits.
const GATE_SHUT_FROM_LEVEL: u8 = 9;
/// spec: weapon.melee.xp.001: Fitness from this level takes the three starved traits' bar.
const STARVED_GATE_FROM_LEVEL: u8 = 6;
/// The traits that shut the Fitness gate at the top levels (identifiers).
const HEAVY_OR_STARVED: [&str; 4] =
	["base:emaciated", "base:obese", "base:veryunderweight", "base:overweight"];
/// The traits that shut the Fitness gate from level 6.
const STARVED_OR_OBESE: [&str; 3] = ["base:emaciated", "base:obese", "base:veryunderweight"];

/// spec: weapon.melee.xp.001: Strength experience is multiplied by this when the proteins are above [`WELL_FED_PROTEINS`] and below [`MOST_PROTEINS`].
const WELL_FED_FACTOR: f32 = 1.5;
const WELL_FED_PROTEINS: f32 = 50.0;
const MOST_PROTEINS: f32 = 300.0;
/// spec: weapon.melee.xp.001: and by this when they are below [`STARVED_PROTEINS`].
const STARVED_FACTOR: f32 = 0.7;
const STARVED_PROTEINS: f32 = -300.0;

/// The Fitness statistic is its level over this less one.
const FITNESS_STAT_DIVISOR: f32 = 5.0;

/// A level the skill reached or lost by an addition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelChange {
	/// The level the skill has now.
	pub level: u8,
	/// The skill rose to the level (false: it fell to it).
	pub gained: bool,
}

/// What an addition that was not blocked did: the amount that went in after the clamp and the levels it crossed, in the order they were crossed.
#[derive(Debug, Clone, PartialEq)]
pub struct ExperienceChange {
	pub perk: Perk,
	pub added: f32,
	pub levels: Vec<LevelChange>,
}

/// WM19 step 2: whether the nutrition gate shuts Fitness out for a character of this level with these traits.
pub fn fitness_gate_is_shut(
	level: u8,
	has_trait: impl Fn(&str) -> bool,
) -> bool {
	let shut_by = |names: &[&str]| names.iter().any(|name| has_trait(name));
	if level >= GATE_SHUT_FROM_LEVEL {
		shut_by(&HEAVY_OR_STARVED)
	} else if level >= STARVED_GATE_FROM_LEVEL {
		shut_by(&STARVED_OR_OBESE)
	} else {
		false
	}
}

/// WM19 step 3: what Strength experience is multiplied by for a character with these proteins.
pub fn strength_protein_factor(proteins: f32) -> f32 {
	if proteins > WELL_FED_PROTEINS && proteins < MOST_PROTEINS {
		WELL_FED_FACTOR
	} else if proteins < STARVED_PROTEINS {
		STARVED_FACTOR
	} else {
		1.0
	}
}

/// WM19 step 7: the levels between `before` and `after`, one step at a time: each level gained going up, each level fallen to going down.
pub fn level_changes(
	before: u8,
	after: u8,
) -> Vec<LevelChange> {
	if after >= before {
		(before + 1..=after)
			.map(|level| LevelChange {
				level,
				gained: true,
			})
			.collect()
	} else {
		(after..before)
			.rev()
			.map(|level| LevelChange {
				level,
				gained: false,
			})
			.collect()
	}
}

/// WM19 step 8: the Fitness statistic of a character of this Fitness level.
pub fn fitness_statistic(level: u8) -> f32 {
	f32::from(level) / FITNESS_STAT_DIVISOR - 1.0
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: weapon.melee.xp.001
	#[test]
	fn the_fitness_gate_shuts_by_level_and_trait() {
		let has = |names: &'static [&'static str]| move |name: &str| names.contains(&name);
		assert!(!fitness_gate_is_shut(5, has(&["base:obese"])), "below level 6 the gate is open");
		assert!(fitness_gate_is_shut(6, has(&["base:obese"])));
		assert!(fitness_gate_is_shut(8, has(&["base:emaciated"])));
		assert!(
			!fitness_gate_is_shut(8, has(&["base:overweight"])),
			"overweight shuts only from level 9"
		);
		assert!(fitness_gate_is_shut(9, has(&["base:overweight"])));
		assert!(!fitness_gate_is_shut(9, has(&["base:athletic"])));
	}

	// ledger: weapon.melee.xp.001
	#[test]
	fn strength_is_scaled_by_the_proteins() {
		assert_eq!(strength_protein_factor(100.0), 1.5);
		assert_eq!(strength_protein_factor(50.0), 1.0);
		assert_eq!(strength_protein_factor(300.0), 1.0);
		assert_eq!(strength_protein_factor(-301.0), 0.7);
		assert_eq!(strength_protein_factor(0.0), 1.0);
	}

	#[test]
	fn every_level_crossed_is_listed_once_in_the_order_it_was_crossed() {
		let up = level_changes(1, 3);
		assert_eq!(
			up,
			vec![
				LevelChange {
					level: 2,
					gained: true
				},
				LevelChange {
					level: 3,
					gained: true
				}
			]
		);
		let down = level_changes(3, 1);
		assert_eq!(
			down,
			vec![
				LevelChange {
					level: 2,
					gained: false
				},
				LevelChange {
					level: 1,
					gained: false
				}
			]
		);
		assert!(level_changes(2, 2).is_empty());
	}

	#[test]
	fn the_fitness_statistic_runs_from_minus_one_at_level_0_to_one_at_level_10() {
		assert_eq!(fitness_statistic(0), -1.0);
		assert_eq!(fitness_statistic(5), 0.0);
		assert_eq!(fitness_statistic(10), 1.0);
	}
}
