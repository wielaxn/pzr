//! The wound of a zombie attack on a character (spec `sim/injury-medicine.md` W1 and W6, `sim/clothing.md` H1 to H3).
//!
//! An attack on a part asked always makes a wound of one of three kinds, unless the clothing worn on the part stops it. Which part
//! and when the attack lands is the attacker's client's decision (W6); this module has what happens to the body once it does.
//!
//! A laceration and a bite also set the part bleeding for a time that depends on the part, and a bite flags the wound infected (zombie-behaviour
//! F6); a scratch does neither. Not built: whole-body infection (not attributable in the measurement), the Fast and Slow Healer
//! intervals and the `InjurySeverity` option (W4). Those wounds are made as at the default severity with no healing trait.

use crate::logic::body_parts::{BodyPart, PartInjury};

/// W6: the shares of the kinds of wound, over 8,300 attack calls.
const BITE_SHARE: f64 = 0.386;
const LACERATION_SHARE: f64 = 0.424;
/// W1: the draw intervals of the healing time of each kind, in game hours, and the pain per unit of time.
const SCRATCH_TIME: (f32, f32) = (7.0, 15.0);
const SCRATCH_PAIN_PER_TIME: f32 = 1.7;
const LACERATION_TIME: (f32, f32) = (10.0, 20.0);
const LACERATION_PAIN_PER_TIME: f32 = 2.5;
const BITE_TIME: (f32, f32) = (50.0, 80.0);
const BITE_PAIN: f32 = 50.0;
/// F6: the seconds a laceration bleeds, by part: (shortest, longest) of the landed wounds read back. Left and right parts are alike
/// (the upper arm was seen on the left only); a part not in the list was never seen wounded.
const LACERATION_BLEEDING: [(&[BodyPart], (f32, f32)); 6] = [
	(&[BodyPart::HandLeft, BodyPart::HandRight], (2.26, 2.97)),
	(&[BodyPart::ForearmLeft, BodyPart::ForearmRight], (3.09, 4.81)),
	(&[BodyPart::UpperArmLeft, BodyPart::UpperArmRight], (5.80, 6.18)),
	(&[BodyPart::TorsoUpper], (5.84, 6.24)),
	(&[BodyPart::TorsoLower], (10.70, 10.70)),
	(&[BodyPart::Neck], (17.65, 17.65)),
];
/// F6: the seconds a bite bleeds on a clean part, by part (one reading each).
const BITE_BLEEDING: [(&[BodyPart], (f32, f32)); 3] = [
	(&[BodyPart::HandLeft, BodyPart::HandRight], (1.75, 1.75)),
	(&[BodyPart::ForearmLeft, BodyPart::ForearmRight], (4.21, 4.21)),
	(&[BodyPart::TorsoUpper], (6.98, 6.98)),
];
/// Clothing H1: the defense of a part is a percentage, the chance that the wound is stopped.
const PERCENT: f64 = 100.0;

/// The kind of wound a zombie attack makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZombieWoundKind {
	Bite,
	Laceration,
	Scratch,
}

/// W6: the kind of the wound from a draw in `[0, 1)`: bite 0.386, laceration 0.424, scratch the rest (0.190).
pub fn roll_wound_kind(draw: f64) -> ZombieWoundKind {
	if draw < BITE_SHARE {
		ZombieWoundKind::Bite
	} else if draw < BITE_SHARE + LACERATION_SHARE {
		ZombieWoundKind::Laceration
	} else {
		ZombieWoundKind::Scratch
	}
}

/// Clothing H1: whether the wound gets through the worn defense for its kind at the part (a percentage, at most 100), from a draw in
/// `[0, 1)`. The wound is stopped with a chance equal to the defense.
pub fn wound_gets_through(
	defense_percent: f32,
	draw: f64,
) -> bool {
	draw * PERCENT >= f64::from(defense_percent)
}

/// F6: the range of seconds a wound of this kind bleeds on this part, `None` when it does not bleed (a scratch) or the part was never seen
/// with that wound.
fn bleeding_range(
	kind: ZombieWoundKind,
	part: BodyPart,
) -> Option<(f32, f32)> {
	let table: &[(&[BodyPart], (f32, f32))] = match kind {
		ZombieWoundKind::Scratch => return None,
		ZombieWoundKind::Laceration => &LACERATION_BLEEDING,
		ZombieWoundKind::Bite => &BITE_BLEEDING,
	};
	table.iter().find(|(parts, _)| parts.contains(&part)).map(|(_, range)| *range)
}

/// The draws that make one wound, each in `[0, 1)`.
#[derive(Debug, Clone, Copy)]
pub struct WoundDraws {
	/// The healing time of the wound.
	pub time: f32,
	/// The bleeding time within the part's range.
	pub bleeding: f32,
}

/// W1, F6: makes the wound on `part_name`'s injury: sets the healing time of its kind and the pain that goes with it; a laceration and a
/// bite set the bleeding time of the part, and a bite flags the wound infected. A second wound on a part adds its own fields and keeps
/// the earlier one's.
pub fn make_zombie_wound(
	part: &mut PartInjury,
	part_name: BodyPart,
	kind: ZombieWoundKind,
	draws: WoundDraws,
) {
	// pzr:dev D041 a zombie wound sets the healing time, pain, bleeding time and the bite's infected flag; parts never seen wounded do not bleed, healer traits and injury severity are not read, and a second bleeding wound keeps the longer bleeding time
	let between = |(low, high): (f32, f32), draw: f32| low + (high - low) * draw;
	match kind {
		ZombieWoundKind::Scratch => {
			part.scratch_time = between(SCRATCH_TIME, draws.time);
			part.additional_pain = SCRATCH_PAIN_PER_TIME * part.scratch_time;
		}
		ZombieWoundKind::Laceration => {
			part.cut_time = between(LACERATION_TIME, draws.time);
			part.additional_pain = LACERATION_PAIN_PER_TIME * part.cut_time;
		}
		ZombieWoundKind::Bite => {
			part.bite_time = between(BITE_TIME, draws.time);
			part.additional_pain = BITE_PAIN;
			part.infected = true;
		}
	}
	if let Some(range) = bleeding_range(kind, part_name) {
		part.bleeding_time = part.bleeding_time.max(between(range, draws.bleeding));
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec W6: bite 0.386, laceration 0.424, scratch 0.190 on a bare part.
	#[test]
	fn the_kinds_have_the_measured_shares() {
		let draws = 100_000;
		let count = |kind| {
			(0..draws).filter(|n| roll_wound_kind(f64::from(*n) / f64::from(draws)) == kind).count()
				as f64
				/ f64::from(draws)
		};
		assert!((count(ZombieWoundKind::Bite) - 0.386).abs() < 1e-4);
		assert!((count(ZombieWoundKind::Laceration) - 0.424).abs() < 1e-4);
		assert!((count(ZombieWoundKind::Scratch) - 0.190).abs() < 1e-4);
	}

	// spec clothing H1: a defense of d percent stops d percent of the wounds; none stops none, 100 stops all.
	#[test]
	fn the_defense_is_the_chance_to_be_stopped() {
		assert!(wound_gets_through(0.0, 0.0));
		assert!(!wound_gets_through(100.0, 0.999_999));
		assert!(!wound_gets_through(20.0, 0.19));
		assert!(wound_gets_through(20.0, 0.20));
	}

	fn draws(
		time: f32,
		bleeding: f32,
	) -> WoundDraws {
		WoundDraws {
			time,
			bleeding,
		}
	}

	// spec W1: scratch time U(7, 15) with pain 1.7 x time; cut time U(10, 20) with 2.5 x time; bite time U(50, 80) with pain 50.
	#[test]
	fn each_kind_sets_its_time_and_pain_inside_the_intervals() {
		for (kind, low, high) in [
			(ZombieWoundKind::Scratch, 7.0, 15.0),
			(ZombieWoundKind::Laceration, 10.0, 20.0),
			(ZombieWoundKind::Bite, 50.0, 80.0),
		] {
			for draw in [0.0, 0.5, 0.999] {
				let mut part = PartInjury::default();
				make_zombie_wound(&mut part, BodyPart::HandLeft, kind, draws(draw, 0.5));
				let time = match kind {
					ZombieWoundKind::Scratch => part.scratch_time,
					ZombieWoundKind::Laceration => part.cut_time,
					ZombieWoundKind::Bite => part.bite_time,
				};
				assert!(time >= low && time <= high, "{kind:?} {time}");
				let pain = match kind {
					ZombieWoundKind::Scratch => 1.7 * time,
					ZombieWoundKind::Laceration => 2.5 * time,
					ZombieWoundKind::Bite => 50.0,
				};
				assert!((part.additional_pain - pain).abs() < 1e-4);
			}
		}
	}

	fn wounded(
		part_name: BodyPart,
		kinds: &[ZombieWoundKind],
	) -> PartInjury {
		let mut part = PartInjury::default();
		for kind in kinds {
			make_zombie_wound(&mut part, part_name, *kind, draws(0.5, 0.5));
		}
		part
	}

	// spec F6: a scratch does not bleed and is not infected; a laceration bleeds (2.3 on a hand to 17.65 on the neck) and is not infected.
	#[test]
	fn a_scratch_does_not_bleed_and_a_laceration_bleeds_by_part() {
		let scratch = wounded(BodyPart::Neck, &[ZombieWoundKind::Scratch]);
		assert_eq!((scratch.bleeding_time, scratch.infected), (0.0, false));
		let cut = |part| wounded(part, &[ZombieWoundKind::Laceration]);
		assert!((cut(BodyPart::HandRight).bleeding_time - 2.615).abs() < 1e-3);
		assert_eq!(cut(BodyPart::Neck).bleeding_time, 17.65);
		assert_eq!(cut(BodyPart::TorsoLower).bleeding_time, 10.70);
		assert!(!cut(BodyPart::Neck).infected);
		let lows: Vec<f32> = [BodyPart::HandLeft, BodyPart::ForearmLeft, BodyPart::UpperArmLeft]
			.map(|part| cut(part).bleeding_time)
			.to_vec();
		assert!(lows.windows(2).all(|pair| pair[0] < pair[1]), "{lows:?}");
	}

	// spec F6: a bite bleeds 1.75 (hand), 4.21 (forearm), 6.98 (upper torso) and is always flagged infected.
	#[test]
	fn a_bite_bleeds_by_part_and_is_always_infected() {
		let bite = |part| wounded(part, &[ZombieWoundKind::Bite]);
		assert_eq!(bite(BodyPart::HandLeft).bleeding_time, 1.75);
		assert_eq!(bite(BodyPart::ForearmRight).bleeding_time, 4.21);
		assert_eq!(bite(BodyPart::TorsoUpper).bleeding_time, 6.98);
		for part in BodyPart::ALL {
			assert!(bite(part).infected, "{part:?}");
		}
	}

	// spec F6: a second wound on a part adds its flag and keeps the first; a scratch after a laceration leaves the bleeding as it was.
	#[test]
	fn a_second_wound_keeps_the_first() {
		let both =
			wounded(BodyPart::UpperArmLeft, &[ZombieWoundKind::Laceration, ZombieWoundKind::Bite]);
		assert!(both.cut_time > 0.0 && both.bite_time > 0.0 && both.infected);
		let cut_then_scratch =
			wounded(BodyPart::TorsoUpper, &[ZombieWoundKind::Laceration, ZombieWoundKind::Scratch]);
		let cut_only = wounded(BodyPart::TorsoUpper, &[ZombieWoundKind::Laceration]);
		assert_eq!(cut_then_scratch.bleeding_time, cut_only.bleeding_time);
		assert_eq!(cut_then_scratch.cut_time, cut_only.cut_time);
		assert!(cut_then_scratch.scratch_time > 0.0);
	}
}
