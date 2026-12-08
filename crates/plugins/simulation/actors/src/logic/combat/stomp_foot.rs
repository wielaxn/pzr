//! What a stomp does to the stomper's right foot and shoes (spec `sim/player-combat.md` PA24; `sim/weapon-melee.md` "The stomper's foot").
//!
//! At the end of a stomp the foot is wounded by chance: one in three with no shoes, one in `10 + (the shoes' condition lower chance / 2)` with shoes, by a
//! whole number of added pain and lost health that is larger with no shoes. Independently the shoes lose one condition point one time in their condition lower
//! chance. Measured on 600 stomps (run `wpn4_stomp_knife-20261122T102222Z-409c8b`): barefoot 32.7 percent wounded (5 to 9), shod 4.7 percent (1 to 4; 6.25
//! expected), the left foot never, the shoes lose a point in 8.3 percent (one in 12).

use pz_core::WorldRng;

/// PA24: one chance in this many that a stomp hurts a bare foot.
const BAREFOOT_WOUND_ONE_IN: u64 = 3;
/// PA24: the chance with shoes is one in this many plus half the shoes' condition lower chance (whole numbers).
const SHOD_WOUND_ONE_IN_BASE: i32 = 10;
/// PA24: the least and the most of the added pain and of the lowered health, with no shoes and with shoes.
const BAREFOOT_WOUND_RANGE: (u64, u64) = (5, 9);
const SHOD_WOUND_RANGE: (u64, u64) = (1, 4);

/// What is on the stomper's right foot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Footwear {
	Barefoot,
	/// Shoes whose condition drops with one chance in `condition_lower_chance_one_in`.
	Shod {
		condition_lower_chance_one_in: i32,
	},
}

/// The wound a stomp leaves on the right foot: pain added to it and health taken from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FootWound {
	pub added_pain: f32,
	pub health_lowered: f32,
}

/// What a stomp did to the stomper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StompFoot {
	pub wound: Option<FootWound>,
	/// The shoes lose one point of condition.
	pub shoes_lose_a_point: bool,
}

/// PA24: the foot's wound and the shoes' wear of one stomp. The draws come in a fixed order: the wound's chance, its pain, its health, the shoes' wear.
pub fn roll_stomp_foot(
	footwear: Footwear,
	rng: &mut WorldRng,
) -> StompFoot {
	let (wound_one_in, range) = match footwear {
		Footwear::Barefoot => (BAREFOOT_WOUND_ONE_IN, BAREFOOT_WOUND_RANGE),
		Footwear::Shod {
			condition_lower_chance_one_in,
		} => (
			shod_wound_one_in(condition_lower_chance_one_in),
			SHOD_WOUND_RANGE,
		),
	};
	let hurt = rng.below(wound_one_in) == 0;
	let pain = between(rng, range);
	let health = between(rng, range);
	let wear = match footwear {
		Footwear::Barefoot => false,
		Footwear::Shod {
			condition_lower_chance_one_in,
		} => rng.below(condition_lower_chance_one_in.max(1) as u64) == 0,
	};
	StompFoot {
		wound: hurt.then_some(FootWound {
			added_pain: pain as f32,
			health_lowered: health as f32,
		}),
		shoes_lose_a_point: wear,
	}
}

/// One chance in `10 + lower chance / 2` with shoes of that condition lower chance (at least 1 in 1).
fn shod_wound_one_in(condition_lower_chance_one_in: i32) -> u64 {
	(SHOD_WOUND_ONE_IN_BASE + condition_lower_chance_one_in / 2).max(1) as u64
}

/// A whole number from `least` to `most`, both included.
fn between(
	rng: &mut WorldRng,
	(least, most): (u64, u64),
) -> u64 {
	least + rng.below(most - least + 1)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Shares of 20,000 stomps: how many wounded, how many pairs lost a point.
	fn shares(footwear: Footwear) -> (f64, f64, Vec<f32>) {
		let mut rng = WorldRng::for_stream(0x600d, 7);
		let (mut wounded, mut worn) = (0.0, 0.0);
		let mut pains = Vec::new();
		for _ in 0..20_000 {
			let stomp = roll_stomp_foot(footwear, &mut rng);
			if let Some(wound) = stomp.wound {
				wounded += 1.0;
				pains.push(wound.added_pain);
				assert!(wound.added_pain == wound.added_pain.trunc());
			}
			worn += f64::from(u8::from(stomp.shoes_lose_a_point));
		}
		(wounded / 20_000.0, worn / 20_000.0, pains)
	}

	// ledger: weapon.melee.foot.001
	// spec player-combat PA24, measured: barefoot one stomp in three wounds the right foot by 5 to 9 and nothing wears.
	#[test]
	fn a_bare_foot_is_wounded_one_stomp_in_three_by_five_to_nine() {
		let (wounded, worn, pains) = shares(Footwear::Barefoot);
		assert!((wounded - 1.0 / 3.0).abs() < 0.015, "{wounded}");
		assert_eq!(worn, 0.0);
		assert!(pains.iter().all(|pain| (5.0..=9.0).contains(pain)));
		assert!(pains.contains(&5.0) && pains.contains(&9.0));
	}

	// ledger: weapon.melee.foot.001
	// spec player-combat PA24, measured: shoes of condition lower chance 12 wound one stomp in 16 by 1 to 4 and lose a point one stomp in 12.
	#[test]
	fn shoes_wound_one_stomp_in_sixteen_by_one_to_four_and_lose_a_point_one_in_twelve() {
		let (wounded, worn, pains) = shares(Footwear::Shod {
			condition_lower_chance_one_in: 12,
		});
		assert!((wounded - 1.0 / 16.0).abs() < 0.01, "{wounded}");
		assert!((worn - 1.0 / 12.0).abs() < 0.01, "{worn}");
		assert!(pains.iter().all(|pain| (1.0..=4.0).contains(pain)));
	}
}
