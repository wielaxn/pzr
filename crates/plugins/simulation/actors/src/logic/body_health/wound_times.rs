//! Wound times and the bleeding time fall slowly (spec injury-medicine D2, D4, D7).

use crate::logic::body_health::wound_kinds::WoundKind;
use crate::logic::body_parts::PartInjury;

/// D2: a deep-wound time does not fall under this.
const DEEP_WOUND_TIME_FLOOR: f32 = 3.0;
/// D2: how far the bleeding time falls per update and unit of the multiplier.
const BLEEDING_TIME_DECAY: f64 = 2.0e-5;
/// D4: the bleeding time falls this many times as fast under a bandage.
const BANDAGED_BLEEDING_DECAY_FACTOR: f64 = 10.0;
/// D7: a splinted fracture's time falls this many times the splint factor as fast.
const SPLINT_DECAY_PER_FACTOR: f64 = 10.0;

/// D2, D4, D7: how many times faster than its base rate the wound's time falls on this part now.
fn decay_factor(
	part: &PartInjury,
	kind: WoundKind,
) -> f64 {
	if kind == WoundKind::Fracture && part.splinted && part.splint_factor > 0.0 {
		return SPLINT_DECAY_PER_FACTOR * f64::from(part.splint_factor);
	}
	if part.bandaged {
		kind.bandaged_time_factor()
	} else {
		1.0
	}
}

/// D2, D4: the times of the part's wounds and its bleeding time fall by this update's share. A bleeding flag whose time runs out is cleared.
pub fn decay_wound_times(
	part: &mut PartInjury,
	multiplier: f64,
) {
	for kind in part.carried_wounds().collect::<Vec<_>>() {
		let floor = if kind == WoundKind::DeepWound {
			DEEP_WOUND_TIME_FLOOR
		} else {
			0.0
		};
		let fall = kind.time_decay() * multiplier * decay_factor(part, kind);
		let time = part.wound_time_mut(kind);
		*time = (f64::from(*time) - fall).max(f64::from(floor)) as f32;
		clear_flag_of_healed_wound(part, kind);
	}
	decay_bleeding_time(part, multiplier);
}

// pzr:dev D1700 a wound's flag (scratched, cut, bitten) clears when its time runs out, as the bleeding flag does when its time ends; the original's rule for a flag after its time ends was not measured
fn clear_flag_of_healed_wound(
	part: &mut PartInjury,
	kind: WoundKind,
) {
	if part.wound_time(kind) > 0.0 {
		return;
	}
	match kind {
		WoundKind::Scratch => part.scratched = false,
		WoundKind::Cut => part.cut = false,
		WoundKind::Bite => part.bitten = false,
		WoundKind::DeepWound | WoundKind::Burn | WoundKind::Fracture => {}
	}
}

// pzr:dev D1700 the bleeding flag clears when the bleeding time runs out; the original's rule for the flag after the time ends was not measured (injury-medicine M3 reads a flag whose time is 0, set by script)
fn decay_bleeding_time(
	part: &mut PartInjury,
	multiplier: f64,
) {
	if part.bleeding_time <= 0.0 {
		return;
	}
	let factor = if part.bandaged {
		BANDAGED_BLEEDING_DECAY_FACTOR
	} else {
		1.0
	};
	let left = (f64::from(part.bleeding_time) - BLEEDING_TIME_DECAY * multiplier * factor).max(0.0);
	part.bleeding_time = left as f32;
	if left == 0.0 {
		part.bleeding = false;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec D2: a scratch time falls 1.0e-5 per update and unit of multiplier; a bandage makes a scratch fall 15 times as fast.
	#[test]
	fn a_bandage_speeds_the_fall() {
		let mut part = PartInjury {
			scratch_time: 5.0,
			..PartInjury::default()
		};
		decay_wound_times(&mut part, 1.0);
		assert!((part.scratch_time - (5.0 - 1.0e-5)).abs() < 1e-6);
		part.bandaged = true;
		decay_wound_times(&mut part, 1.0);
		assert!((part.scratch_time - (5.0 - 1.0e-5 - 15.0e-5)).abs() < 1e-6);
	}

	// spec D2: a deep-wound time does not fall under 3.
	#[test]
	fn a_deep_wound_time_stops_at_three() {
		let mut part = PartInjury {
			deep_wound_time: 3.0000001,
			..PartInjury::default()
		};
		decay_wound_times(&mut part, 9.0);
		assert_eq!(part.deep_wound_time, 3.0);
	}

	#[test]
	fn the_bleeding_flag_clears_when_the_time_is_spent() {
		let mut part = PartInjury {
			bleeding_time: 1.0e-5,
			bleeding: true,
			..PartInjury::default()
		};
		decay_wound_times(&mut part, 1.0);
		assert_eq!(part.bleeding_time, 0.0);
		assert!(!part.bleeding);
	}
}
