//! How much weight a character can carry before the heavy-load moodle (spec body-skills S1).

use crate::logic::moodles::{MoodleType, Moodles};

/// S1: the base of the maximum weight, multiplied by the Strength weight modifier.
const BASE_CARRY_WEIGHT: f32 = 8.0;

/// S1: the weight modifier of Strength level 0 to 10 (measured).
const WEIGHT_MODIFIER_BY_STRENGTH: [f32; 11] =
	[0.8, 0.9, 1.07, 1.24, 1.41, 1.58, 1.75, 1.92, 2.09, 2.26, 2.5];

/// The conditions that take weight off the carrying capacity at their higher levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarryPenalty {
	Hungry,
	Thirst,
	Sick,
	Bleeding,
	Injured,
}

impl CarryPenalty {
	/// S1: the weight taken off at a moodle level (Bleeding and Injured are source only, not measured).
	pub fn reduction_at_level(
		self,
		level: u8,
	) -> i32 {
		match (self, level) {
			(CarryPenalty::Hungry | CarryPenalty::Thirst, 2) => 1,
			(CarryPenalty::Hungry | CarryPenalty::Thirst, 3 | 4) => 2,
			(CarryPenalty::Sick | CarryPenalty::Injured, level @ 2..=4) => i32::from(level) - 1,
			(CarryPenalty::Bleeding, 2..=4) => 1,
			_ => 0,
		}
	}
}

/// S1: the Strength weight modifier for a Strength level (levels above 10 count as 10).
pub fn strength_weight_modifier(strength_level: u8) -> f32 {
	let last = WEIGHT_MODIFIER_BY_STRENGTH.len() - 1;
	WEIGHT_MODIFIER_BY_STRENGTH[usize::from(strength_level).min(last)]
}

/// S1: the weight taken off by the hunger, thirst and sickness moodles.
pub fn moodle_weight_reduction(moodles: &Moodles) -> i32 {
	let hunger = CarryPenalty::Hungry.reduction_at_level(moodles.level(MoodleType::Hungry));
	let thirst = CarryPenalty::Thirst.reduction_at_level(moodles.level(MoodleType::Thirst));
	let sickness = CarryPenalty::Sick.reduction_at_level(moodles.level(MoodleType::Sick));
	hunger + thirst + sickness
}

/// S1: the most a character can carry. `reduction` is the sum of the moodle reductions of the previous update;
/// `carry_factor` is the character's own factor (1 unless set; its effect is source only).
pub fn max_carry_weight(
	strength_level: u8,
	reduction: i32,
	carry_factor: f32,
) -> i32 {
	let from_strength = (BASE_CARRY_WEIGHT * strength_weight_modifier(strength_level)) as i32;
	let reduced = (from_strength - reduction).max(0);
	(reduced as f32 * carry_factor) as i32
}
