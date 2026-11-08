//! The walk injury variable: how much the lower body's injuries slow the walk (spec movement-combat V6).

use super::constants::{
	BANDAGED_SHARE, BITE_DIVISOR, BULLET_VALUE, CUT_TIME_MINIMUM, FOOT_BANDAGED_SHARE,
	FOOT_BURN_TIME_MINIMUM, FOOT_START_VALUE, FOOT_STITCHED_VALUE, FRACTURE_TIME_LONG,
	FRACTURE_TIME_LONGEST, FRACTURE_VALUE, FRACTURE_VALUE_LONG, FRACTURE_VALUE_LONGEST,
	SCRATCH_TIME_MINIMUM, SPLINT_FACTOR_DIVISOR, SPLINT_FIXED_RELIEF, SPLINT_RELIEF_LIMIT,
};
use super::quirks::MovementQuirks;
use crate::logic::body_parts::{BodyPart, Injuries, PartInjury};

/// V6: the lower-body parts in the order the loop meets them. Odd positions (1st, 3rd, ...) add to the first total,
/// even ones to the second.
const LOWER_BODY: [BodyPart; 7] = [
	BodyPart::Groin,
	BodyPart::UpperLegLeft,
	BodyPart::UpperLegRight,
	BodyPart::LowerLegLeft,
	BodyPart::LowerLegRight,
	BodyPart::FootLeft,
	BodyPart::FootRight,
];

/// V6: the measured divisors of the scratch, cut, burn and deep-wound times of a part.
#[derive(Debug, Clone, Copy)]
struct Divisors {
	scratch: f32,
	cut: f32,
	burn: f32,
	deep: f32,
}

/// V6: groin, upper legs and lower legs.
const LEG_DIVISORS: Divisors = Divisors {
	scratch: 45.0,
	cut: 55.0,
	burn: 15.0,
	deep: 20.0,
};
/// V6: feet.
const FOOT_DIVISORS: Divisors = Divisors {
	scratch: 35.0,
	cut: 45.0,
	burn: 10.0,
	deep: 15.0,
};

fn is_foot(part: BodyPart) -> bool {
	matches!(part, BodyPart::FootLeft | BodyPart::FootRight)
}

fn divisors_of(part: BodyPart) -> Divisors {
	if is_foot(part) {
		FOOT_DIVISORS
	} else {
		LEG_DIVISORS
	}
}

/// V6: a foot with one of these starts from the foot value instead of 0.
fn foot_starts_hurt(injury: &PartInjury) -> bool {
	injury.burn_time > FOOT_BURN_TIME_MINIMUM
		|| injury.stitch_time > 0.0
		|| injury.bite_time > 0.0
		|| injury.deep_wounded
		|| injury.splinted
		|| injury.fracture_time > 0.0
		|| injury.has_glass
}

/// V6: whether the part has a time-based injury that adds its terms.
fn has_timed_injury(injury: &PartInjury) -> bool {
	injury.scratch_time > SCRATCH_TIME_MINIMUM
		|| injury.cut_time > CUT_TIME_MINIMUM
		|| injury.burn_time > 0.0
		|| injury.deep_wound_time > 0.0
		|| injury.splinted
		|| injury.fracture_time > 0.0
		|| injury.bite_time > 0.0
}

/// V6: the value a fracture gives, by its time, less the splint's relief, not below 0.
fn fracture_value(injury: &PartInjury) -> f32 {
	let mut value = if injury.fracture_time > FRACTURE_TIME_LONGEST {
		FRACTURE_VALUE_LONGEST
	} else if injury.fracture_time > FRACTURE_TIME_LONG {
		FRACTURE_VALUE_LONG
	} else {
		FRACTURE_VALUE
	};
	if injury.splinted {
		value -= SPLINT_FIXED_RELIEF;
		value -= (injury.splint_factor / SPLINT_FACTOR_DIVISOR).min(SPLINT_RELIEF_LIMIT);
	}
	value.max(0.0)
}

/// V6: where a hurt foot starts from.
fn foot_start_value(injury: &PartInjury) -> f32 {
	let mut value = if injury.stitch_time > 0.0 {
		FOOT_STITCHED_VALUE
	} else {
		FOOT_START_VALUE
	};
	if injury.bandaged {
		value *= FOOT_BANDAGED_SHARE;
	}
	value
}

/// V6: the sum of the time terms of a part.
fn timed_terms(
	injury: &PartInjury,
	divisors: Divisors,
) -> f32 {
	injury.scratch_time / divisors.scratch
		+ injury.cut_time / divisors.cut
		+ injury.burn_time / divisors.burn
		+ injury.deep_wound_time / divisors.deep
		+ injury.bite_time / BITE_DIVISOR
}

/// V6: how much one lower-body part slows the walk.
fn part_slowing(
	part: BodyPart,
	injury: &PartInjury,
) -> f32 {
	let mut value = 0.0;
	if is_foot(part) && foot_starts_hurt(injury) {
		value = foot_start_value(injury);
		if injury.fracture_time > 0.0 {
			value = fracture_value(injury);
		}
	}
	if injury.has_bullet {
		return BULLET_VALUE;
	}
	if has_timed_injury(injury) {
		value += timed_terms(injury, divisors_of(part));
		if injury.bandaged {
			value *= BANDAGED_SHARE;
		}
		if injury.fracture_time > 0.0 {
			value = fracture_value(injury);
		}
	}
	value
}

/// V6: the walk injury variable. The parts add alternately to two totals; the variable is their sum, negative when
/// the first total is the larger (the quirk `injury_sign_follows_side_totals`).
pub fn walk_injury(
	injuries: &Injuries,
	quirks: &MovementQuirks,
) -> f32 {
	let mut totals = [0.0_f32; 2];
	for (position, part) in LOWER_BODY.into_iter().enumerate() {
		totals[position % 2] += part_slowing(part, injuries.part(part));
	}
	let sum = totals[0] + totals[1];
	if quirks.injury_sign_follows_side_totals && totals[0] > totals[1] {
		-sum
	} else {
		sum
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn with(
		part: BodyPart,
		change: impl FnOnce(&mut PartInjury),
	) -> Injuries {
		let mut injuries = Injuries::new();
		change(injuries.part_mut(part));
		injuries
	}

	fn faithful(injuries: &Injuries) -> f32 {
		walk_injury(injuries, &MovementQuirks::default())
	}

	#[test]
	fn a_body_with_no_injuries_does_not_slow_the_walk() {
		assert_eq!(faithful(&Injuries::new()), 0.0);
	}

	// Spec V6: a bullet gives 1. The first-loop parts read negative: the groin is first, the right foot is last.
	#[test]
	fn a_bullet_in_the_groin_reads_minus_one_and_one_in_the_right_foot_reads_the_same_with_the_other_sign()
	 {
		let groin = with(BodyPart::Groin, |part| part.has_bullet = true);
		assert_eq!(faithful(&groin), -1.0);
		let right_foot = with(BodyPart::FootRight, |part| part.has_bullet = true);
		assert_eq!(faithful(&right_foot), -1.0);
		let left_foot = with(BodyPart::FootLeft, |part| part.has_bullet = true);
		assert_eq!(faithful(&left_foot), 1.0);
	}

	#[test]
	fn with_the_sign_quirk_off_the_variable_is_the_plain_sum() {
		let groin = with(BodyPart::Groin, |part| part.has_bullet = true);
		let plain = MovementQuirks {
			injury_sign_follows_side_totals: false,
			..MovementQuirks::default()
		};
		assert_eq!(walk_injury(&groin, &plain), 1.0);
	}

	#[test]
	fn a_cut_adds_its_time_over_the_part_divisor_and_a_bandage_halves_it() {
		let cut = with(BodyPart::LowerLegLeft, |part| part.cut_time = 11.0);
		assert!((faithful(&cut) - 11.0 / 55.0).abs() < 1e-6);
		let bandaged = with(BodyPart::LowerLegLeft, |part| {
			part.cut_time = 11.0;
			part.bandaged = true;
		});
		assert!((faithful(&bandaged) - 11.0 / 110.0).abs() < 1e-6);
	}

	#[test]
	fn a_short_scratch_and_a_short_cut_do_not_slow_the_walk() {
		let scratch = with(BodyPart::UpperLegLeft, |part| part.scratch_time = 2.0);
		assert_eq!(faithful(&scratch), 0.0);
		let cut = with(BodyPart::UpperLegLeft, |part| part.cut_time = 5.0);
		assert_eq!(faithful(&cut), 0.0);
	}

	// Spec V6: a fracture time up to 10 gives 0.4, above 10 0.7, above 20 1.0; a splint of factor 5 takes 0.2 and 0.5 off.
	#[test]
	fn a_fracture_replaces_the_value_and_a_splint_lowers_it() {
		let fractured = |time: f32| with(BodyPart::UpperLegLeft, |part| part.fracture_time = time);
		assert_eq!(faithful(&fractured(5.0)), 0.4);
		assert_eq!(faithful(&fractured(15.0)), 0.7);
		assert_eq!(faithful(&fractured(25.0)), 1.0);
		let splinted = with(BodyPart::UpperLegRight, |part| {
			part.fracture_time = 15.0;
			part.splinted = true;
			part.splint_factor = 5.0;
		});
		assert!((faithful(&splinted) - 0.0).abs() < 1e-6);
	}

	#[test]
	fn a_hurt_foot_starts_from_one_and_a_stitched_bandaged_one_from_0_49() {
		let glass = with(BodyPart::FootLeft, |part| part.has_glass = true);
		assert_eq!(faithful(&glass), 1.0);
		let stitched = with(BodyPart::FootLeft, |part| {
			part.stitch_time = 10.0;
			part.bandaged = true;
		});
		assert!((faithful(&stitched) - 0.49).abs() < 1e-6);
	}
}
