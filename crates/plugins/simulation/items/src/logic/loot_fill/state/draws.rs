//! Draws the state rules share: a whole number from a range, and a share of a range that is small more often than large.

use pz_core::WorldRng;

/// A whole number from `low` to `high`, both included; `low` when the range is empty.
pub(super) fn whole_between(
	rng: &mut WorldRng,
	low: i32,
	high: i32,
) -> i32 {
	if high <= low {
		return low;
	}
	rng.int_in_range(i64::from(low), i64::from(high)).map_or(low, |value| value as i32)
}

/// The smallest of `count` uniform draws from 0 to 1: a share of a whole that is small more often than large.
pub(super) fn smallest_of_uniform(
	rng: &mut WorldRng,
	count: u32,
) -> f64 {
	(0..count).map(|_| rng.unit_f64()).fold(1.0, f64::min)
}

/// The whole number of `of_whole` parts that `share` of a whole is, counting a part begun as a whole one, and at least one part.
pub(super) fn parts_begun(
	share: f64,
	of_whole: i32,
) -> i32 {
	((share * f64::from(of_whole)).ceil() as i32).clamp(1, of_whole.max(1))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_part_begun_counts_whole_and_never_less_than_one() {
		assert_eq!(parts_begun(0.0, 10), 1);
		assert_eq!(parts_begun(0.11, 10), 2);
		assert_eq!(parts_begun(1.0, 10), 10);
	}

	#[test]
	fn the_smallest_of_several_draws_is_below_one_and_an_empty_range_gives_its_low_end() {
		let mut rng = WorldRng::from_seed(7);
		assert!(smallest_of_uniform(&mut rng, 3) < 1.0);
		assert_eq!(whole_between(&mut rng, 5, 3), 5);
		let drawn = whole_between(&mut rng, 2, 4);
		assert!((2..=4).contains(&drawn));
	}
}
