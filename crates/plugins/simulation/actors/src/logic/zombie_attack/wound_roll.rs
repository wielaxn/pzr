//! Whether a landed attack wounds and with which kind (spec player-danger DG4).

use pz_core::WorldRng;

use crate::logic::combat::zombie_wound::ZombieWoundKind;
use crate::logic::zombie_attack::thresholds::WoundThresholds;

/// The rolls are whole numbers from 0 to this many minus one.
const ROLL_SIDES: u64 = 100;

/// DG4: the victim is wounded when a roll is above the wound threshold; the kind is a scratch, a laceration when a second roll is above the
/// laceration threshold, and a bite when a third roll is above the bite threshold and the zombie can bite (the bite wins over the laceration).
pub fn roll_wound(
	thresholds: &WoundThresholds,
	zombie_can_bite: bool,
	rng: &mut WorldRng,
) -> Option<ZombieWoundKind> {
	let above = |rng: &mut WorldRng, threshold: i32| rng.below(ROLL_SIDES) as i32 > threshold;
	if !above(rng, thresholds.wound) {
		return None;
	}
	let laceration = above(rng, thresholds.laceration);
	let bite = above(rng, thresholds.bite) && zombie_can_bite;
	Some(if bite {
		ZombieWoundKind::Bite
	} else if laceration {
		ZombieWoundKind::Laceration
	} else {
		ZombieWoundKind::Scratch
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::zombie_attack::side::AttackSide;
	use crate::logic::zombie_attack::thresholds::{ThresholdInputs, wound_thresholds};

	/// The shares of none, scratch, laceration and bite over `draws` attacks.
	fn shares(
		thresholds: &WoundThresholds,
		can_bite: bool,
		draws: u32,
	) -> [f64; 4] {
		let mut rng = WorldRng::from_seed(11);
		let mut counts = [0u32; 4];
		for _ in 0..draws {
			let slot = match roll_wound(thresholds, can_bite, &mut rng) {
				None => 0,
				Some(ZombieWoundKind::Scratch) => 1,
				Some(ZombieWoundKind::Laceration) => 2,
				Some(ZombieWoundKind::Bite) => 3,
			};
			counts[slot] += 1;
		}
		counts.map(|count| f64::from(count) / f64::from(draws))
	}

	fn front_no_weapon() -> WoundThresholds {
		wound_thresholds(&ThresholdInputs {
			weapon_level: None,
			attackers: 1,
			thick_skinned: false,
			thin_skinned: false,
			drag_down: false,
			side: AttackSide::Front,
			rear_vulnerability: 3,
			inactive_zombie: false,
		})
	}

	// spec DG4: in front with no weapon 0.89 are wounded, of them scratch 0.5676, laceration 0.2924, bite 0.14.
	#[test]
	fn the_front_mix_is_eleven_percent_none_and_a_bite_in_eight() {
		let found = shares(&front_no_weapon(), true, 200_000);
		for (share, expected) in found.iter().zip([0.11, 0.89 * 0.5676, 0.89 * 0.2924, 0.89 * 0.14])
		{
			assert!((share - expected).abs() < 0.005, "{found:?}");
		}
	}

	// spec DG4: a zombie that cannot bite makes no bite.
	#[test]
	fn a_zombie_that_cannot_bite_makes_none() {
		assert_eq!(shares(&front_no_weapon(), false, 20_000)[3], 0.0);
	}
}
