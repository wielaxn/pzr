//! The swing speed factor of a melee press: how fast the swing's animation plays (spec combat-hit S1 to S4; measured with 1,019 cases of the swing
//! check, 0 differing). Larger is faster.

use crate::logic::body_parts::{BodyPart, Injuries, PartInjury};

/// S1: the weapon term before the weapon's own numbers.
const BASE_TERM: f32 = 0.8;
/// S1: the weapon term of a weapon of the Axe category, and of a character with the Axeman trait.
const AXE_TERM_FACTOR: f32 = 0.8;
/// S1: a two-handed weapon held in one hand.
const ONE_HAND_FACTOR: f32 = 0.77;
/// S1: what each level of the weapon, of Fitness and of the two tiredness moodles adds or takes.
const PER_WEAPON_LEVEL: f32 = 0.03;
const PER_FITNESS_LEVEL: f32 = 0.02;
const PER_TIRED_LEVEL: f32 = 0.07;
/// The random factor of a swing lies between these two numbers.
const RANDOM_LOWEST: f32 = 1.1;
const RANDOM_HIGHEST: f32 = 1.2;
/// The factor is held between these two numbers, then a heavy swing animation multiplies it.
const FLOOR: f32 = 0.8;
const CEILING: f32 = 1.6;
const HEAVY_SWING_FACTOR: f32 = 1.2;
/// S2: a right-arm part whose pain is above this holds the factor at its floor.
const ARM_PAIN_LIMIT: f32 = 20.0;

/// S2: the right-arm parts and the divisors of their scratch, cut, burn and deep-wound times (movement-combat V6).
const ARM_PARTS: [(BodyPart, ArmDivisors); 3] = [
	(BodyPart::HandRight, ArmDivisors::LOWER),
	(BodyPart::ForearmRight, ArmDivisors::LOWER),
	(BodyPart::UpperArmRight, ArmDivisors::UPPER),
];

#[derive(Clone, Copy)]
struct ArmDivisors {
	scratch: f32,
	cut: f32,
	burn: f32,
	deep: f32,
}

impl ArmDivisors {
	const LOWER: ArmDivisors = ArmDivisors {
		scratch: 85.0,
		cut: 95.0,
		burn: 45.0,
		deep: 60.0,
	};
	const UPPER: ArmDivisors = ArmDivisors {
		scratch: 65.0,
		cut: 75.0,
		burn: 35.0,
		deep: 40.0,
	};
}

/// What the swing speed reads about the weapon and the character (S1 to S4).
#[derive(Debug, Clone, Copy)]
pub struct SwingSpeedInputs {
	/// The weapon script's `BaseSpeed`.
	pub base_speed: f32,
	/// The weapon has the Axe category.
	pub axe: bool,
	/// The character has the Axeman trait.
	pub axeman: bool,
	/// A two-handed weapon held in one hand.
	pub two_handed_in_one_hand: bool,
	pub weapon_level: u8,
	pub fitness_level: u8,
	pub endurance_level: u8,
	pub heavy_load_level: u8,
	/// The weapon's swing animation is the heavy one.
	pub heavy_swing: bool,
}

/// S2: how much the injuries of the right arm slow the swing, and whether one of its parts is at the pain cliff.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ArmSlowing {
	pub slowing: f32,
	pub at_floor: bool,
}

/// S2: the slowing of the three right-arm parts. A part with a pain above the limit, a bite or stitches holds the factor at its floor.
pub fn arm_slowing(injuries: &Injuries) -> ArmSlowing {
	let mut total = ArmSlowing::default();
	for (part, divisors) in ARM_PARTS {
		let injury = injuries.part(part);
		if part_pain(injury) > ARM_PAIN_LIMIT || injury.bite_time > 0.0 || injury.stitch_time > 0.0
		{
			total.at_floor = true;
		} else {
			total.slowing += part_slowing(injury, divisors);
		}
	}
	total
}

/// The pain of a part: the added pain and the wound terms (injury-medicine D3).
pub fn part_pain(injury: &PartInjury) -> f32 {
	const SCRATCH: f32 = 1.7;
	const CUT: f32 = 2.5;
	const DEEP_WOUND: f32 = 3.7;
	injury.additional_pain
		+ SCRATCH * injury.scratch_time
		+ CUT * injury.cut_time
		+ DEEP_WOUND * injury.deep_wound_time
		+ injury.burn_time
		+ injury.fracture_time
}

/// V6: the slowing of one arm part; a fracture reads 0.4 up to a time of 10 and 0.7 above.
fn part_slowing(
	injury: &PartInjury,
	divisors: ArmDivisors,
) -> f32 {
	const FRACTURE_SHORT: f32 = 0.4;
	const FRACTURE_LONG: f32 = 0.7;
	const FRACTURE_SHORT_UP_TO: f32 = 10.0;
	const SCRATCH_ABOVE: f32 = 2.0;
	const CUT_ABOVE: f32 = 5.0;
	if injury.fracture_time > 0.0 {
		return if injury.fracture_time <= FRACTURE_SHORT_UP_TO {
			FRACTURE_SHORT
		} else {
			FRACTURE_LONG
		};
	}
	let mut slowing = 0.0;
	if injury.scratch_time > SCRATCH_ABOVE {
		slowing += injury.scratch_time / divisors.scratch;
	}
	if injury.cut_time > CUT_ABOVE {
		slowing += injury.cut_time / divisors.cut;
	}
	if injury.burn_time > 0.0 {
		slowing += injury.burn_time / divisors.burn;
	}
	if injury.deep_wound_time > 0.0 {
		slowing += injury.deep_wound_time / divisors.deep;
	}
	slowing
}

/// S3: the clothing factor is one minus the sum of the shortfalls of the worn items' `CombatSpeedModifier`.
pub fn clothing_factor(modifiers: impl IntoIterator<Item = f32>) -> f32 {
	1.0 - modifiers.into_iter().map(|modifier| 1.0 - modifier).sum::<f32>()
}

/// S1: the base before the random factor.
pub fn swing_speed_base(
	inputs: &SwingSpeedInputs,
	arm: ArmSlowing,
	clothing: f32,
) -> f32 {
	let mut weapon = BASE_TERM * inputs.base_speed;
	if inputs.axe && !inputs.axeman {
		weapon *= AXE_TERM_FACTOR;
	}
	if inputs.two_handed_in_one_hand {
		weapon *= ONE_HAND_FACTOR;
	}
	let tired = f32::from(inputs.endurance_level) + f32::from(inputs.heavy_load_level);
	let base = weapon
		+ PER_WEAPON_LEVEL * f32::from(inputs.weapon_level)
		+ PER_FITNESS_LEVEL * f32::from(inputs.fitness_level)
		- PER_TIRED_LEVEL * tired;
	base * (1.0 - arm.slowing) * clothing
}

/// The swing speed of a press: the base times the random factor `draw` (0 to 1 picks between 1.1 and 1.2), held between the floor and the ceiling,
/// times the heavy swing factor. A right arm at the pain cliff holds the factor at its floor.
pub fn swing_speed(
	inputs: &SwingSpeedInputs,
	arm: ArmSlowing,
	clothing: f32,
	draw: f32,
) -> f32 {
	let random = RANDOM_LOWEST + (RANDOM_HIGHEST - RANDOM_LOWEST) * draw;
	let held = if arm.at_floor {
		FLOOR
	} else {
		(swing_speed_base(inputs, arm, clothing) * random).clamp(FLOOR, CEILING)
	};
	if inputs.heavy_swing {
		held * HEAVY_SWING_FACTOR
	} else {
		held
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn bat() -> SwingSpeedInputs {
		SwingSpeedInputs {
			base_speed: 1.0,
			axe: false,
			axeman: false,
			two_handed_in_one_hand: false,
			weapon_level: 0,
			fitness_level: 5,
			endurance_level: 0,
			heavy_load_level: 0,
			heavy_swing: false,
		}
	}

	#[test]
	fn the_base_adds_the_levels_and_takes_the_tiredness() {
		let inputs = SwingSpeedInputs {
			weapon_level: 4,
			endurance_level: 1,
			..bat()
		};
		let base = swing_speed_base(&inputs, ArmSlowing::default(), 1.0);
		assert!((base - (0.8 + 0.12 + 0.1 - 0.07)).abs() < 1e-6);
	}

	#[test]
	fn an_axe_without_the_trait_and_a_two_hander_in_one_hand_slow_the_weapon_term_alone() {
		let inputs = SwingSpeedInputs {
			axe: true,
			two_handed_in_one_hand: true,
			..bat()
		};
		let base = swing_speed_base(&inputs, ArmSlowing::default(), 1.0);
		assert!((base - (0.8 * 0.8 * 0.77 + 0.1)).abs() < 1e-6);
	}

	#[test]
	fn the_speed_is_held_between_the_floor_and_the_ceiling_and_a_heavy_swing_scales_after() {
		let fast = SwingSpeedInputs {
			base_speed: 2.0,
			..bat()
		};
		assert_eq!(swing_speed(&fast, ArmSlowing::default(), 1.0, 0.5), CEILING);
		let slow = SwingSpeedInputs {
			base_speed: 0.1,
			heavy_swing: true,
			..bat()
		};
		assert!((swing_speed(&slow, ArmSlowing::default(), 1.0, 0.5) - FLOOR * 1.2).abs() < 1e-6);
	}

	#[test]
	fn the_draw_spreads_the_speed_by_a_tenth() {
		let low = swing_speed(&bat(), ArmSlowing::default(), 1.0, 0.0);
		let high = swing_speed(&bat(), ArmSlowing::default(), 1.0, 1.0);
		assert!((high / low - RANDOM_HIGHEST / RANDOM_LOWEST).abs() < 1e-5);
	}

	#[test]
	fn a_scratched_hand_slows_by_its_time_over_the_divisor_and_a_cut_of_ten_is_at_the_pain_cliff() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::HandRight).scratch_time = 10.0;
		let scratched = arm_slowing(&injuries);
		assert!((scratched.slowing - 10.0 / 85.0).abs() < 1e-6 && !scratched.at_floor);
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::HandRight).cut_time = 10.0;
		assert!(arm_slowing(&injuries).at_floor);
	}

	#[test]
	fn the_clothing_shortfalls_add() {
		assert!((clothing_factor([0.95, 0.9]) - 0.85).abs() < 1e-6);
	}
}
