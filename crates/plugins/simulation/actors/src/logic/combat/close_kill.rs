//! The knife that stays in the zombie after a close kill (spec `sim/weapon-melee.md` WM10, measured: "Measured on the stock: the shove, the stomp, the knife close kill
//! and the shove cells").
//!
//! A knife's close kill leaves the knife in the zombie one time in `8 + 2 (Small Blade level + 1)`: ten at level 0 (41 of 439 close kills, 9.3 percent, 95 percent
//! 7.0 to 12.4). A zombie that is attacking takes it more often, one in `3 + 2 (level + 1)`; that chance was not measured.

use pz_core::WorldRng;

/// WM10: the one-in of a zombie that does not attack is this plus two for each level of the weapon's skill plus one.
const STAYS_ONE_IN_BASE: u64 = 8;
/// WM10 (source only, not measured): the same for a zombie that is attacking.
const STAYS_ONE_IN_BASE_WHEN_ATTACKING: u64 = 3;
const STAYS_ONE_IN_PER_LEVEL: u64 = 2;

/// Whether the knife stays in the zombie, from the Small Blade level of the killer and the zombie's state.
pub fn knife_stays_in_zombie(
	small_blade_level: u8,
	zombie_attacking: bool,
	rng: &mut WorldRng,
) -> bool {
	let base = if zombie_attacking {
		STAYS_ONE_IN_BASE_WHEN_ATTACKING
	} else {
		STAYS_ONE_IN_BASE
	};
	let one_in = base + STAYS_ONE_IN_PER_LEVEL * (u64::from(small_blade_level) + 1);
	rng.below(one_in) == 0
}

#[cfg(test)]
mod tests {
	use super::*;

	fn share(
		level: u8,
		attacking: bool,
	) -> f64 {
		let mut rng = WorldRng::for_stream(0x6b6e, u64::from(level));
		let stays = (0..40_000).filter(|_| knife_stays_in_zombie(level, attacking, &mut rng)).count();
		stays as f64 / 40_000.0
	}

	// ledger: weapon.melee.closekill.001
	// spec weapon-melee WM10, measured: one in ten at Small Blade 0, one in 12 at level 1, one in 18 at level 5; one in 5 at level 0 for an attacking zombie.
	#[test]
	fn the_knife_stays_one_time_in_eight_plus_two_a_level_plus_one() {
		assert!((share(0, false) - 0.1).abs() < 0.006);
		assert!((share(1, false) - 1.0 / 12.0).abs() < 0.006);
		assert!((share(5, false) - 1.0 / 20.0).abs() < 0.006);
		assert!((share(0, true) - 1.0 / 5.0).abs() < 0.008);
	}
}
