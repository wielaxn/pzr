//! When a stumble over a fence drops the items of both hands (spec weapon-equip WE16, measured on the stock: 6 of 130 stumbles, 5.4 percent at Nimble 0 and
//! 3.8 percent at Nimble 5).

use pz_core::WorldRng;

/// The first draw of a stumble is one in this plus the Nimble level.
const HOLE_ODDS_BASE: u32 = 4;
/// Once the first draw has come, the second is one in this.
const DROP_ODDS: u32 = 4;

/// Whether one stumble drops the hand items: the first draw (one in 4 plus the Nimble level), then the second (one in 4).
pub fn stumble_drops_hands(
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
		let dropped = (0..runs).filter(|_| stumble_drops_hands(nimble_level, &mut rng)).count();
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

	/// The stock's counts: 3 of 56 run stumbles at Nimble 0 (95 percent interval 1.8 to 14.6 percent) and 2 of 52 at Nimble 5 (1.1 to 13.0 percent).
	#[test]
	fn the_shares_are_inside_the_measured_intervals() {
		assert!((0.018..=0.146).contains(&share_dropping(0)));
		assert!((0.011..=0.130).contains(&share_dropping(5)));
	}
}
