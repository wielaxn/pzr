//! The starting health of a zombie from the Toughness option (spec `sim/zombie-behaviour.md` B3).

use pz_core::WorldRng;

use super::tunables::ToughnessTunables;

/// The option that draws the health from the whole range.
const RANDOM_OPTION: u8 = 4;

/// The health a new zombie has: option 1 (tough), 2 (normal) or 3 (fragile) give a base plus a uniform part up to the spread; option 4,
/// the stock, draws from the whole range. Any other value reads as 2.
pub fn starting_health(
	option: u8,
	tunables: &ToughnessTunables,
	rng: &mut WorldRng,
) -> f32 {
	if option == RANDOM_OPTION {
		let (low, high) = tunables.random_range;
		return low + (high - low) * rng.unit_f64() as f32;
	}
	let index = match option {
		1 => 0,
		3 => 2,
		_ => 1,
	};
	tunables.base_by_option[index] + tunables.spread * rng.unit_f64() as f32
}

#[cfg(test)]
mod tests {
	use super::*;

	fn health_range(option: u8) -> (f32, f32) {
		let tunables = ToughnessTunables::default();
		let mut rng = WorldRng::from_seed(5);
		let draws: Vec<f32> =
			(0..2000).map(|_| starting_health(option, &tunables, &mut rng)).collect();
		let low = draws.iter().copied().fold(f32::MAX, f32::min);
		let high = draws.iter().copied().fold(f32::MIN, f32::max);
		(low, high)
	}

	// spec B3: tough 3.5 plus up to 0.3, normal 1.5 plus up to 0.3, fragile 0.5 plus up to 0.3, random 0.58 to 3.8 over the range.
	#[test]
	fn the_options_give_the_measured_ranges() {
		for (option, low, high) in [(1, 3.5, 3.8), (2, 1.5, 1.8), (3, 0.5, 0.8), (4, 0.58, 3.8)] {
			let (seen_low, seen_high) = health_range(option);
			assert!(seen_low >= low && seen_high <= high, "{option}: {seen_low} {seen_high}");
			assert!(seen_low < low + 0.06 * (high - low) + 0.03, "{option}: reaches the bottom");
			assert!(seen_high > high - 0.06 * (high - low) - 0.03, "{option}: reaches the top");
		}
	}
}
