//! The base speed (spec movement-combat V1, V5, V7, V8): what a character's state allows before the walk and run
//! variables are cut from it.

use super::constants::{
	ADRENALINE_DIVISOR, ADRENALINE_FROM_PANIC_LEVEL, FACTOR_DISTANCE_SHARE, HEALTHY_BASE_SPEED,
	LEG_PAIN_DIVISOR, LEG_PAIN_FREE, SPEED_GAINED_PER_BANDAGED_TORSO_PART,
	SPEED_LOST_PER_ENDURANCE_LEVEL, SPEED_LOST_PER_HEAVY_LOAD_LEVEL,
	SPEED_LOST_PER_INJURED_TORSO_PART,
};
use crate::logic::body_parts::{BodyPart, Injuries};

/// V1: the parts whose injuries slow the base speed.
const TORSO_PARTS: [BodyPart; 4] =
	[BodyPart::TorsoUpper, BodyPart::TorsoLower, BodyPart::Head, BodyPart::Neck];

/// What the base speed reads.
#[derive(Debug, Clone, Copy)]
pub struct BaseSpeedInputs<'a> {
	pub endurance_level: u8,
	pub heavy_load_level: u8,
	pub panic_level: u8,
	pub adrenaline_junkie: bool,
	/// V4: the shoe-and-bag factor.
	pub gear_factor: f32,
	/// PL-V2: what wet natural ground and sand take off the base speed, from `ground_speed_penalty`.
	pub ground_penalty: f32,
	pub injuries: &'a Injuries,
}

/// V8: what an adrenaline junkie gains from panic at the third panic level or higher.
fn adrenaline_gain(inputs: &BaseSpeedInputs<'_>) -> f32 {
	if inputs.adrenaline_junkie && inputs.panic_level >= ADRENALINE_FROM_PANIC_LEVEL {
		(f32::from(inputs.panic_level) + 1.0) / ADRENALINE_DIVISOR
	} else {
		0.0
	}
}

/// V1, V5: the torso, head and neck terms: 0.1 off for each injured part, 0.05 on for each bandaged one.
fn torso_terms(injuries: &Injuries) -> f32 {
	let mut change = 0.0;
	for part in TORSO_PARTS {
		let injury = injuries.part(part);
		if injury.counts_as_injured() {
			change -= SPEED_LOST_PER_INJURED_TORSO_PART;
		}
		if injury.bandaged {
			change += SPEED_GAINED_PER_BANDAGED_TORSO_PART;
		}
	}
	change
}

/// V1, V7: the left upper leg's added pain above 20, over 100. No other part's pain counts.
fn leg_pain_term(injuries: &Injuries) -> f32 {
	let pain = injuries.part(BodyPart::UpperLegLeft).additional_pain;
	if pain > LEG_PAIN_FREE {
		(pain - LEG_PAIN_FREE) / LEG_PAIN_DIVISOR
	} else {
		0.0
	}
}

/// V1: the base speed, scaled at the end by how far the shoe-and-bag factor is from 1.
pub fn base_speed(inputs: &BaseSpeedInputs<'_>) -> f32 {
	let mut speed = HEALTHY_BASE_SPEED
		- SPEED_LOST_PER_ENDURANCE_LEVEL * f32::from(inputs.endurance_level)
		- SPEED_LOST_PER_HEAVY_LOAD_LEVEL * f32::from(inputs.heavy_load_level);
	speed += adrenaline_gain(inputs);
	speed += torso_terms(inputs.injuries);
	speed -= leg_pain_term(inputs.injuries);
	speed -= inputs.ground_penalty;
	speed * (1.0 - (1.0 - inputs.gear_factor).abs() * FACTOR_DISTANCE_SHARE)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn healthy(injuries: &Injuries) -> BaseSpeedInputs<'_> {
		BaseSpeedInputs {
			endurance_level: 0,
			heavy_load_level: 0,
			panic_level: 0,
			adrenaline_junkie: false,
			gear_factor: 1.0,
			ground_penalty: 0.0,
			injuries,
		}
	}

	// Spec V2 examples: a healthy character has base 0.8 with shoes and 0.74 without (factor 0.85).
	#[test]
	fn a_healthy_character_has_base_speed_0_8_with_shoes_and_0_74_without() {
		let injuries = Injuries::new();
		assert!((base_speed(&healthy(&injuries)) - 0.8).abs() < 1e-6);
		let barefoot = BaseSpeedInputs {
			gear_factor: 0.85,
			..healthy(&injuries)
		};
		assert!((base_speed(&barefoot) - 0.74).abs() < 1e-6);
	}

	#[test]
	fn each_endurance_and_heavy_load_level_costs_0_15() {
		let injuries = Injuries::new();
		let tired_and_loaded = BaseSpeedInputs {
			endurance_level: 3,
			heavy_load_level: 4,
			..healthy(&injuries)
		};
		assert!((base_speed(&tired_and_loaded) - (0.8 - 0.45 - 0.6)).abs() < 1e-6);
	}

	// Spec V8: the trait gains (panic level + 1) / 20 from panic level 3; without the trait panic changes nothing.
	#[test]
	fn an_adrenaline_junkie_gains_speed_from_panic_level_three() {
		let injuries = Injuries::new();
		let panicking = |level, junkie| BaseSpeedInputs {
			panic_level: level,
			adrenaline_junkie: junkie,
			..healthy(&injuries)
		};
		assert!((base_speed(&panicking(2, true)) - 0.8).abs() < 1e-6);
		assert!((base_speed(&panicking(3, true)) - 1.0).abs() < 1e-6);
		assert!((base_speed(&panicking(4, true)) - 1.05).abs() < 1e-6);
		assert!((base_speed(&panicking(4, false)) - 0.8).abs() < 1e-6);
	}

	#[test]
	fn only_the_left_upper_legs_added_pain_slows_and_only_above_20() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::UpperLegLeft).additional_pain = 40.0;
		injuries.part_mut(BodyPart::UpperLegRight).additional_pain = 80.0;
		assert!((base_speed(&healthy(&injuries)) - 0.6).abs() < 1e-6);
		injuries.part_mut(BodyPart::UpperLegLeft).additional_pain = 20.0;
		assert!((base_speed(&healthy(&injuries)) - 0.8).abs() < 1e-6);
	}

	#[test]
	fn torso_injuries_slow_and_bandages_help_whether_or_not_injured() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::Head).cut_time = 4.0;
		injuries.part_mut(BodyPart::Neck).bandaged = true;
		assert!((base_speed(&healthy(&injuries)) - (0.8 - 0.1 + 0.05)).abs() < 1e-6);
	}
}
