//! The uses left of a drainable a fill spawns (spec: sim/loot-spawning.md LT12, LT13, LT14, LT19).

use pz_core::WorldRng;

use super::draws::{parts_begun, smallest_of_uniform, whole_between};
use super::wear::Wear;

// pzr:dev D520 the part-used shares and spreads follow fitted chances, not the original's mechanism
/// LT12 (measured over 150 drainable types, 1,500 candles, batteries and lighters): the chance that a drainable of a plain list is partly used; the
/// uses left are uniform from 1 to the full amount.
const PLAIN_PART_USED_CHANCE: f64 = 0.4;
/// LT12 (fitted: 1,500 lighters of the five lists with no wear switch, 1,298 partly used; 0.850 of 900 in three lists and 0.888 of 600 in the other two):
/// the chance that an item the script marks as usually less than full is partly used.
const LESS_FULL_PART_USED_CHANCE: f64 = 0.87;
/// LT12 (fitted with the chance above, chi-square 11.4 over 9 bins): the draws of which the smallest is the share left of such an item.
const LESS_FULL_SHARE_DRAWS: u32 = 2;
/// LT14 (fitted: 300 each of lighter, battery and candle, 667 of 900 at one use): the chance that a worn list leaves one use.
const WORN_ONE_USE_CHANCE: f64 = 0.74;
/// LT13 (fitted: the same three, 805 of 900 at one use): the chance that a trash list leaves one use.
const TRASH_ONE_USE_CHANCE: f64 = 0.9;

/// What a drainable is, as far as the state rules ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrainableProfile {
	/// The uses of a full item.
	pub full_uses: i32,
	/// The script marks it as usually less than full.
	pub less_than_full: bool,
	/// The script says it spawns full except in a laundry.
	pub spawns_full: bool,
}

/// The uses the item is left with, or `None` when it stays full.
pub fn uses_at_spawn(
	drainable: DrainableProfile,
	wear: Wear,
	rng: &mut WorldRng,
) -> Option<i32> {
	if drainable.full_uses <= 1 || wear == Wear::Pristine {
		return None;
	}
	match wear {
		Wear::Trash => one_use_or_any(drainable, TRASH_ONE_USE_CHANCE, rng),
		Wear::Worn => one_use_or_any(drainable, WORN_ONE_USE_CHANCE, rng),
		Wear::Rotten | Wear::Plain | Wear::Pristine => plain_uses(drainable, rng),
	}
}

fn one_use_or_any(
	drainable: DrainableProfile,
	one_use_chance: f64,
	rng: &mut WorldRng,
) -> Option<i32> {
	if rng.chance(one_use_chance) {
		return Some(1);
	}
	Some(whole_between(rng, 1, drainable.full_uses))
}

fn plain_uses(
	drainable: DrainableProfile,
	rng: &mut WorldRng,
) -> Option<i32> {
	if drainable.spawns_full {
		return None;
	}
	if drainable.less_than_full {
		return less_than_full_uses(drainable.full_uses, rng);
	}
	rng.chance(PLAIN_PART_USED_CHANCE).then(|| whole_between(rng, 1, drainable.full_uses))
}

fn less_than_full_uses(
	full_uses: i32,
	rng: &mut WorldRng,
) -> Option<i32> {
	rng.chance(LESS_FULL_PART_USED_CHANCE)
		.then(|| parts_begun(smallest_of_uniform(rng, LESS_FULL_SHARE_DRAWS), full_uses))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn candle(less_than_full: bool) -> DrainableProfile {
		DrainableProfile {
			full_uses: 333,
			less_than_full,
			spawns_full: false,
		}
	}

	fn used_share(
		drainable: DrainableProfile,
		wear: Wear,
	) -> f64 {
		let mut rng = WorldRng::from_seed(5);
		let used =
			(0..20_000).filter(|_| uses_at_spawn(drainable, wear, &mut rng).is_some()).count();
		used as f64 / 20_000.0
	}

	#[test]
	fn a_plain_list_part_uses_four_in_ten_and_a_lighter_most_of_the_time() {
		assert!((used_share(candle(false), Wear::Plain) - 0.4).abs() < 0.02);
		assert!((used_share(candle(true), Wear::Plain) - 0.87).abs() < 0.02);
	}

	#[test]
	fn a_shop_list_and_a_single_use_item_stay_full() {
		assert_eq!(used_share(candle(false), Wear::Pristine), 0.0);
		let single = DrainableProfile {
			full_uses: 1,
			..candle(false)
		};
		assert_eq!(used_share(single, Wear::Trash), 0.0);
	}

	#[test]
	fn a_trash_list_leaves_one_use_nine_times_in_ten_and_a_worn_list_most_of_the_time() {
		let mut rng = WorldRng::from_seed(9);
		let ones = |wear, rng: &mut WorldRng| {
			(0..10_000).filter(|_| uses_at_spawn(candle(false), wear, rng) == Some(1)).count()
				as f64
				/ 10_000.0
		};
		assert!((ones(Wear::Trash, &mut rng) - 0.9).abs() < 0.02);
		assert!((ones(Wear::Worn, &mut rng) - 0.74).abs() < 0.02);
	}

	#[test]
	fn an_item_that_spawns_full_stays_full_in_a_plain_list() {
		let towel = DrainableProfile {
			spawns_full: true,
			..candle(false)
		};
		assert_eq!(used_share(towel, Wear::Plain), 0.0);
	}
}
