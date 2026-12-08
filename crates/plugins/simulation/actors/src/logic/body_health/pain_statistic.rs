//! The Pain statistic and its moodle (spec injury-medicine D3, D8, M1; player-danger DG13).

use crate::logic::body_health::wound_kinds::WoundKind;
use crate::logic::body_parts::{BodyPart, Injuries, PartInjury};
use crate::logic::extra_stats::{ExtraStat, ExtraStats};
use crate::logic::moodles::{MoodleType, Moodles};

/// D3: a bandage makes a part's pain two thirds of what it was.
const BANDAGED_PAIN_FACTOR: f64 = 2.0 / 3.0;
/// D3: a splint with this factor or more halves a fracture's pain.
const SPLINT_FACTOR_THAT_HALVES: f32 = 1.0;
/// W1: a glass shard in the wound hurts this much while it is in, and a bullet this much (measured at the default `InjurySeverity`).
const GLASS_PAIN: f64 = 10.0;
const BULLET_PAIN: f64 = 50.0;
/// D8: the target is this share of the weighted sum of the part pains.
const TARGET_SHARE: f64 = 0.5;
/// DG13: the statistic rises by this share of the gap per update.
const RISE_SHARE: f64 = 1.0 / 500.0;
/// M1: the moodle level is refreshed at every update whose number is a multiple of this.
const MOODLE_REFRESH_UPDATES: u32 = 120;
/// M1: the levels start at these values of the statistic (at or above).
const MOODLE_THRESHOLDS: [f32; 4] = [10.0, 20.0, 50.0, 75.0];

/// W1: the pain of a glass shard and of a bullet in the part.
fn lodged_object_pain(part: &PartInjury) -> f64 {
	let glass = if part.has_glass {
		GLASS_PAIN
	} else {
		0.0
	};
	let bullet = if part.has_bullet {
		BULLET_PAIN
	} else {
		0.0
	};
	glass + bullet
}

/// D3, W1: the pain one part feels: its added pain, a lodged glass shard's and bullet's, plus its wounds' by their times, two thirds under a bandage, a fracture's halved by a splint.
pub fn part_pain(part: &PartInjury) -> f64 {
	let wounds: f64 = part
		.carried_wounds()
		.map(|kind| {
			let pain = f64::from(part.wound_time(kind)) * kind.pain_per_time();
			if kind == WoundKind::Fracture
				&& part.splinted
				&& part.splint_factor >= SPLINT_FACTOR_THAT_HALVES
			{
				pain / 2.0
			} else {
				pain
			}
		})
		.sum();
	let pain = f64::from(part.additional_pain) + wounds + lodged_object_pain(part);
	if part.bandaged {
		pain * BANDAGED_PAIN_FACTOR
	} else {
		pain
	}
}

/// D8: what the Pain statistic is moving toward: half the weighted sum of the part pains, not capped.
pub fn pain_target(injuries: &Injuries) -> f64 {
	let weighted: f64 = BodyPart::ALL
		.iter()
		.map(|&part| f64::from(part.pain_weight()) * part_pain(injuries.part(part)))
		.sum();
	weighted * TARGET_SHARE
}

/// DG13, D8: the statistic rises by 1/500 of the gap to the target and falls to it at once; it stays within 0 to 100.
pub fn next_pain(
	current: f32,
	target: f64,
) -> f32 {
	let current = f64::from(current);
	let next = if target > current {
		current + (target - current) * RISE_SHARE
	} else {
		target
	};
	next.clamp(0.0, 100.0) as f32
}

/// M1: the moodle level of a Pain statistic: the number of thresholds it is at or above.
pub fn pain_level(pain: f32) -> u8 {
	MOODLE_THRESHOLDS.iter().filter(|&&threshold| pain >= threshold).count() as u8
}

/// M1, D8: one update of the statistic. The moodle is refreshed from the statistic as the update finds it, before it moves, at every
/// 120th update.
pub fn update_pain(
	injuries: &Injuries,
	extra: &mut ExtraStats,
	moodles: &mut Moodles,
	update_number: u32,
) {
	let current = extra.get(ExtraStat::Pain);
	if update_number % MOODLE_REFRESH_UPDATES == 0 {
		moodles.set_level(MoodleType::Pain, pain_level(current));
	}
	extra.set(ExtraStat::Pain, f64::from(next_pain(current, pain_target(injuries))));
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec D8: the target is half the weighted sum of the part pains: Hand_L with 120 added pain aims at 60 (the statistic read 12.66 after
	// 120 updates, 60 x (1 - 0.998^120) = 12.8 less the fall of the added pain); every part at 30 aims at 323.4.
	#[test]
	fn the_target_is_half_the_weighted_sum() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::HandLeft).additional_pain = 120.0;
		assert!((pain_target(&injuries) - 60.0).abs() < 1e-6);
		for part in BodyPart::ALL {
			injuries.part_mut(part).additional_pain = 30.0;
		}
		assert!((pain_target(&injuries) - 323.4).abs() < 1e-3);
	}

	// ledger: sim.danger.pain.stat.001
	// spec DG13: the rise is 1/500 of the gap, the fall is at once.
	#[test]
	fn pain_rises_slowly_and_falls_at_once() {
		assert!((next_pain(0.0, 50.0) - 0.1).abs() < 1e-6);
		assert_eq!(next_pain(40.0, 12.0), 12.0);
		assert_eq!(next_pain(99.9, 250.0) <= 100.0, true);
	}

	// spec M1: level 1 from 10, 2 from 20, 3 from 50, 4 from 75.
	#[test]
	fn the_moodle_levels_start_at_the_thresholds() {
		assert_eq!(pain_level(9.99), 0);
		assert_eq!(pain_level(10.0), 1);
		assert_eq!(pain_level(50.0), 3);
		assert_eq!(pain_level(75.0), 4);
	}
}
