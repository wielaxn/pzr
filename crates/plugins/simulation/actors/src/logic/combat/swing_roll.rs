//! The damage number a melee swing hands to each target it hits, and the numbers around it: the perk modifiers of the weapon, the multipliers of a critical
//! swing and of a swing at the floor, the arm pain that divides the damage (spec `sim/weapon-melee.md` WM6, WM7, WM9; `sim/weapon-items.md` WI7;
//! `sim/weapon-wear.md` WW2).
//!
//! Plain functions over numbers. The hit index and arm pain terms are from the text of the spec: the stock run that measures the hit index has not been made.

use pz_items::weapon::WeaponSkill;

use super::hit_on_zombie::hitting_mod;
use super::melee_damage::fatigue_factor;
use super::swing_speed::part_pain;
use crate::logic::body_parts::{BodyPart, Injuries};

/// WI7: the perk level from which the weapon's damage modifier is 1.1 and 1.2.
const DAMAGE_BONUS_FROM_LEVEL: u8 = 3;
const HIGH_DAMAGE_BONUS_FROM_LEVEL: u8 = 7;
const DAMAGE_BONUS: f32 = 1.1;
const HIGH_DAMAGE_BONUS: f32 = 1.2;
/// WI7: the perk level from which the reach grows by 1.2 and the endurance cost falls to 0.8.
const LONG_REACH_FROM_LEVEL: u8 = 7;
const LONG_REACH_FACTOR: f32 = 1.2;
const LOW_FATIGUE_FROM_LEVEL: u8 = 8;
const LOW_FATIGUE_FACTOR: f32 = 0.8;
/// WM6: the weight traits that lower the damage of a light attacker.
const UNDERWEIGHT_FACTOR: f32 = 0.8;
const VERY_UNDERWEIGHT_FACTOR: f32 = 0.6;
const EMACIATED_FACTOR: f32 = 0.4;
/// WM7 (b): the pains of the arms above this divide the damage by their sum over 10, held between 1 and 30.
const ARM_PAIN_THRESHOLD: f32 = 10.0;
const ARM_PAIN_DIVISOR_UNIT: f32 = 10.0;
const ARM_PAIN_DIVISOR_MOST: f32 = 30.0;
/// WM7 (b): the parts whose pain counts, from the left hand to the right upper arm.
const ARM_PARTS: [BodyPart; 6] = [
	BodyPart::HandLeft,
	BodyPart::HandRight,
	BodyPart::ForearmLeft,
	BodyPart::ForearmRight,
	BodyPart::UpperArmLeft,
	BodyPart::UpperArmRight,
];
/// WM7 (c): the hit index `i` divides the damage by `(i + 1) x 0.5`.
const HIT_INDEX_DIVISOR_STEP: f32 = 0.5;
/// WM7 (d): a panic or stress level above this subtracts a tenth for each level.
const FEAR_LEVEL_ABOVE: u8 = 1;
const FEAR_SUBTRACTED_PER_LEVEL: f32 = 0.1;
/// WM7 (d): a number that falls below nothing becomes this.
const SMALLEST_DAMAGE: f32 = 0.1;
/// WM9: a critical swing multiplies by at least this, a swing at the floor by at least that.
const CRITICAL_LEAST_MULTIPLIER: f32 = 2.0;
const FLOOR_LEAST_MULTIPLIER: f32 = 5.0;
/// WW2: the share of the maximum damage and of the critical multiplier a dull edge keeps is `(sharpness + 1) / 2`.
const DULL_EDGE_SHARE: f32 = 0.5;

/// The level in the perk a weapon's modifiers read (WI7): only the Blunt, Axe and Spear categories have modifiers; every other weapon reads no bonus.
pub fn modifier_perk_level(skill: WeaponSkill, perk_level: u8) -> u8 {
	match skill {
		WeaponSkill::Blunt | WeaponSkill::Axe | WeaponSkill::Spear => perk_level,
		WeaponSkill::SmallBlunt | WeaponSkill::LongBlade | WeaponSkill::SmallBlade => 0,
	}
}

/// WI7: the weapon's damage modifier, 1.0 for levels 0 to 2, 1.1 for 3 to 6 and 1.2 from 7.
pub fn damage_modifier(level: u8) -> f32 {
	if level >= HIGH_DAMAGE_BONUS_FROM_LEVEL {
		HIGH_DAMAGE_BONUS
	} else if level >= DAMAGE_BONUS_FROM_LEVEL {
		DAMAGE_BONUS
	} else {
		1.0
	}
}

/// WI7: the multiplier of the weapon's `MaxRange` for the hit list, 1.2 from level 7.
pub fn range_modifier(level: u8) -> f32 {
	if level >= LONG_REACH_FROM_LEVEL {
		LONG_REACH_FACTOR
	} else {
		1.0
	}
}

/// WI7: the multiplier of the endurance a swing and a hit cost, 0.8 from level 8.
pub fn fatigue_modifier(level: u8) -> f32 {
	if level >= LOW_FATIGUE_FROM_LEVEL {
		LOW_FATIGUE_FACTOR
	} else {
		1.0
	}
}

/// WM6: the reduction of a light attacker, by the weight traits they have (they multiply when more than one is held).
pub fn weight_trait_reduction(has_trait: impl Fn(&str) -> bool) -> f32 {
	[
		("base:underweight", UNDERWEIGHT_FACTOR),
		("base:veryunderweight", VERY_UNDERWEIGHT_FACTOR),
		("base:emaciated", EMACIATED_FACTOR),
	]
	.into_iter()
	.filter(|(name, _)| has_trait(name))
	.map(|(_, factor)| factor)
	.product()
}

/// WW2: `(sharpness + 1) / 2`, 1 at full sharpness; a weapon with no edge keeps its numbers.
pub fn sharpness_share(sharpness: Option<f32>) -> f32 {
	sharpness.map_or(1.0, |sharpness| DULL_EDGE_SHARE * (sharpness + 1.0))
}

/// WW2: the maximum damage of an edge that is not sharp: `Min + (Max - Min) x share` when the maximum is above the minimum.
pub fn sharpened_maximum(min_damage: f32, max_damage: f32, share: f32) -> f32 {
	if max_damage > min_damage {
		min_damage + (max_damage - min_damage) * share
	} else {
		max_damage
	}
}

/// WM7 (b): the pains of the arms added up (the wound terms and the added pain of each part).
pub fn arm_pain_total(injuries: &Injuries) -> f32 {
	ARM_PARTS
		.iter()
		.map(|&part| part_pain(injuries.part(part)))
		.sum()
}

/// What the roll of one target's damage number reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RollInputs {
	/// The weapon's damage range after sharpness (WW2).
	pub min_damage: f32,
	pub max_damage: f32,
	/// A two-handed weapon held in one hand: the draw loses its lower bound (WM7 a).
	pub two_handed_in_one_hand: bool,
	/// The perk level of WI7 (`modifier_perk_level`).
	pub perk_level: u8,
	pub strength_level: u8,
	/// The weight traits' reduction (`weight_trait_reduction`).
	pub trait_factor: f32,
	/// The arms' pains added up (`arm_pain_total`).
	pub arm_pain: f32,
	/// 0 for the first target of the swing, 1 for the second, and so on.
	pub hit_index: usize,
	pub panic_level: u8,
	pub stress_level: u8,
	pub endurance_level: u8,
	pub tired_level: u8,
}

/// WM6 and WM7: the damage number `D` for one target, from a draw in `[0, 1)`.
pub fn roll_damage(inputs: &RollInputs, draw: f32) -> f32 {
	let mut damage = drawn_in_range(inputs, draw)
		* damage_modifier(inputs.perk_level)
		* hitting_mod(inputs.strength_level)
		* inputs.trait_factor;
	damage /= arm_pain_divisor(inputs.arm_pain);
	damage /= (inputs.hit_index as f32 + 1.0) * HIT_INDEX_DIVISOR_STEP;
	damage = after_fear(damage, inputs.panic_level, inputs.stress_level);
	damage * fatigue_factor(inputs.endurance_level) * fatigue_factor(inputs.tired_level)
}

/// WM6 and WM7 (a): a point of the weapon's range; with a two-handed weapon in one hand the range starts at 0 and is as wide as before.
fn drawn_in_range(inputs: &RollInputs, draw: f32) -> f32 {
	let width = inputs.max_damage - inputs.min_damage;
	if inputs.two_handed_in_one_hand && width > 0.0 {
		width * draw
	} else {
		inputs.min_damage + width * draw
	}
}

/// WM7 (b): above a total pain of 10 the damage is divided by the total over 10, at most 30.
fn arm_pain_divisor(arm_pain: f32) -> f32 {
	if arm_pain > ARM_PAIN_THRESHOLD {
		(arm_pain / ARM_PAIN_DIVISOR_UNIT).clamp(1.0, ARM_PAIN_DIVISOR_MOST)
	} else {
		1.0
	}
}

/// WM7 (d): a tenth off for each level of panic and of stress above the first; a number that falls below nothing becomes a tenth.
fn after_fear(damage: f32, panic_level: u8, stress_level: u8) -> f32 {
	let subtracted: f32 = [panic_level, stress_level]
		.into_iter()
		.filter(|&level| level > FEAR_LEVEL_ABOVE)
		.map(|level| FEAR_SUBTRACTED_PER_LEVEL * f32::from(level))
		.sum();
	let left = damage - subtracted;
	if left < 0.0 { SMALLEST_DAMAGE } else { left }
}

/// What multiplies the damage the hit applied (WM9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingMultipliers {
	pub critical: bool,
	pub on_the_floor: bool,
	/// The weapon's `CritDmgMultiplier` times the share of WW2.
	pub weapon_critical: f32,
}

/// WM9: a critical swing multiplies the damage applied by the larger of 2 and the weapon's multiplier, and a swing at the floor by the larger of 5 and it.
pub fn damage_multiplier(swing: &SwingMultipliers) -> f32 {
	let mut factor = 1.0;
	if swing.critical {
		factor *= swing.weapon_critical.max(CRITICAL_LEAST_MULTIPLIER);
	}
	if swing.on_the_floor {
		factor *= swing.weapon_critical.max(FLOOR_LEAST_MULTIPLIER);
	}
	factor
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A baseball bat in both hands swung by a character of Strength 5 at perk level 0, with nothing else against them.
	fn bat() -> RollInputs {
		RollInputs {
			min_damage: 0.8,
			max_damage: 1.1,
			two_handed_in_one_hand: false,
			perk_level: 0,
			strength_level: 5,
			trait_factor: 1.0,
			arm_pain: 0.0,
			hit_index: 0,
			panic_level: 0,
			stress_level: 0,
			endurance_level: 0,
			tired_level: 0,
		}
	}

	fn near(got: f32, expected: f32) {
		assert!((got - expected).abs() < 1e-4, "{got} against {expected}");
	}

	// WM6 and WM7 (c): the first target takes double: a draw at the top of the bat's range is 2.2, the bottom 1.6.
	#[test]
	fn the_first_target_takes_double_the_range_of_the_weapon() {
		near(roll_damage(&bat(), 0.0), 1.6);
		near(roll_damage(&bat(), 0.999_999), 2.2);
	}

	// WM7 (c): the divisor is (i + 1) x 0.5: x2, x1, x0.667, x0.5 for the first four targets.
	#[test]
	fn later_targets_take_less() {
		let at = |hit_index| roll_damage(&RollInputs { hit_index, ..bat() }, 0.0);
		near(at(1), 0.8);
		near(at(2), 0.8 / 1.5);
		near(at(3), 0.4);
	}

	// WI7: the damage modifier steps 1.0, 1.1, 1.2 at perk levels 3 and 7; strength 0 and 10 give 0.75 and 1.25 around the 1.0 of strength 5.
	#[test]
	fn the_perk_and_strength_scale_the_roll() {
		let at = |perk_level, strength_level| {
			roll_damage(
				&RollInputs {
					perk_level,
					strength_level,
					..bat()
				},
				0.0,
			)
		};
		near(at(2, 5), 1.6);
		near(at(3, 5), 1.76);
		near(at(7, 5), 1.92);
		near(at(0, 0), 1.2);
		near(at(0, 10), 2.0);
	}

	// WM7 (a): a two-handed weapon in one hand draws from 0 to Max - Min.
	#[test]
	fn a_two_handed_weapon_in_one_hand_loses_the_lower_bound() {
		let one_hand = RollInputs {
			two_handed_in_one_hand: true,
			..bat()
		};
		near(roll_damage(&one_hand, 0.0), 0.0);
		near(roll_damage(&one_hand, 1.0), 0.6);
	}

	// Measured, golden `wpn2_melee`: the additional pain of the arm parts at 0, 20, 40 and 80 each (six parts: totals 0, 120, 240, 480) took the mean
	// damage argument of the bat to 8.2, 4.5 and 3.2 percent of the mean of the first (1.77, 0.145, 0.080, 0.057).
	#[test]
	fn arm_pain_divides_by_its_total_over_ten_up_to_thirty() {
		let with = |arm_pain| roll_damage(&RollInputs { arm_pain, ..bat() }, 0.5);
		let free = with(0.0);
		near(with(10.0) / free, 1.0);
		near(with(120.0) / free, 1.0 / 12.0);
		near(with(240.0) / free, 1.0 / 24.0);
		near(with(480.0) / free, 1.0 / 30.0);
	}

	// WM7 (d): a panic or stress level above 1 takes a tenth a level off, and a result below nothing is a tenth.
	#[test]
	fn fear_takes_a_tenth_a_level_and_never_leaves_less_than_a_tenth() {
		let with = |panic_level, stress_level| {
			roll_damage(
				&RollInputs {
					panic_level,
					stress_level,
					..bat()
				},
				0.0,
			)
		};
		near(with(1, 1), 1.6);
		near(with(2, 0), 1.4);
		near(with(2, 3), 1.6 - 0.2 - 0.3);
		let frail = RollInputs {
			max_damage: 0.1,
			min_damage: 0.1,
			panic_level: 4,
			..bat()
		};
		near(roll_damage(&frail, 0.0), 0.1);
	}

	// WM7 (f), movement-combat C2 item 5: the endurance moodle level multiplies by 1, 0.5, 0.2, 0.1, 0.05.
	#[test]
	fn a_tired_attacker_does_less() {
		let at = |endurance_level| {
			roll_damage(
				&RollInputs {
					endurance_level,
					..bat()
				},
				0.0,
			)
		};
		near(at(1) / at(0), 0.5);
		near(at(4) / at(0), 0.05);
	}

	// WM6: the weight traits multiply: Underweight 0.8, Very Underweight 0.6, Emaciated 0.4.
	#[test]
	fn light_attackers_do_less() {
		near(
			weight_trait_reduction(|name| name == "base:underweight"),
			0.8,
		);
		near(weight_trait_reduction(|name| name == "base:emaciated"), 0.4);
		near(
			weight_trait_reduction(|name| name != "base:asthmatic"),
			0.8 * 0.6 * 0.4,
		);
		near(weight_trait_reduction(|_| false), 1.0);
	}

	// WI7: only the Blunt, Axe and Spear perks give modifiers: a machete at long blade 10 reads 0.
	#[test]
	fn only_three_categories_have_perk_modifiers() {
		assert_eq!(modifier_perk_level(WeaponSkill::Blunt, 10), 10);
		assert_eq!(modifier_perk_level(WeaponSkill::Spear, 4), 4);
		assert_eq!(modifier_perk_level(WeaponSkill::LongBlade, 10), 0);
		assert_eq!(modifier_perk_level(WeaponSkill::SmallBlunt, 10), 0);
		near(range_modifier(6), 1.0);
		near(range_modifier(7), 1.2);
		near(fatigue_modifier(7), 1.0);
		near(fatigue_modifier(8), 0.8);
	}

	// WW2: a dull weapon keeps `(sharpness + 1) / 2` of its range above the minimum; a weapon with no range keeps its number.
	#[test]
	fn a_dull_edge_lowers_the_maximum_damage() {
		near(sharpness_share(Some(1.0)), 1.0);
		near(sharpness_share(Some(0.0)), 0.5);
		near(sharpness_share(None), 1.0);
		near(sharpened_maximum(0.8, 1.1, 0.5), 0.95);
		near(sharpened_maximum(1.0, 1.0, 0.5), 1.0);
	}

	// WM9: critical swings multiply by at least 2, swings at the floor by at least 5, the weapon's own number when it is larger.
	#[test]
	fn critical_and_floor_swings_multiply_the_damage() {
		let swing = |critical, on_the_floor, weapon_critical| {
			damage_multiplier(&SwingMultipliers {
				critical,
				on_the_floor,
				weapon_critical,
			})
		};
		near(swing(false, false, 5.0), 1.0);
		near(swing(true, false, 1.0), 2.0);
		near(swing(true, false, 5.0), 5.0);
		near(swing(false, true, 2.0), 5.0);
		near(swing(false, true, 12.0), 12.0);
	}
}
