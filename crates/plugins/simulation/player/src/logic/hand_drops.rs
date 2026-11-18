//! When the knee routine drops the items of both hands (spec weapon-equip WE16 item 4, player-traversal TF5). Specified from the spec text; the stumble
//! with items in the hands was not measured.

use pz_core::WorldRng;

/// TF5: the chance of the clothing's hole is one in this plus the Nimble level.
const HOLE_ODDS_BASE: u32 = 4;
/// TF5: once the hole has come, one in this of them drops the items of the hands.
const DROP_ODDS: u32 = 4;

/// Whether one run of the knee routine drops the hand items: the hole's draw (one in 4 plus the Nimble level), then the drop's draw (one in 4).
pub fn knee_routine_drops_hands(
	nimble_level: u8,
	rng: &mut WorldRng,
) -> bool {
	let hole_odds = HOLE_ODDS_BASE + u32::from(nimble_level);
	rng.chance(1.0 / f64::from(hole_odds)) && rng.chance(1.0 / f64::from(DROP_ODDS))
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The share of runs that drop, over many draws.
	fn share_dropping(nimble_level: u8) -> f64 {
		let mut rng = WorldRng::from_seed(7);
		let runs = 40_000;
		let dropped = (0..runs).filter(|_| knee_routine_drops_hands(nimble_level, &mut rng)).count();
		dropped as f64 / f64::from(runs)
	}

	#[test]
	fn the_share_that_drops_is_one_in_sixteen_at_nimble_0() {
		assert!((share_dropping(0) - 1.0 / 16.0).abs() < 0.006);
	}

	#[test]
	fn nimble_makes_the_drop_rarer() {
		assert!((share_dropping(6) - 1.0 / 40.0).abs() < 0.005);
	}
}
