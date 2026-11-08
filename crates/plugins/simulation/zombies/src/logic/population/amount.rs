//! How many outdoor zombies a chunk gets when it is made for the first time (spec `sim/zombie-population.md` P1 to P5, P19).
//!
//! A chunk holds a zombie with a chance that depends on its stored intensity (or a flat chance with the uniform distribution). The
//! options and the world day scale the number of zombies in that group: the factor is the population-multiplier curve times a
//! straight line from the start multiplier on day 0 to the peak multiplier on the peak day. The factor's whole part is always
//! there, its fraction is a chance of one more. So at the stock options a chunk has 0 or 1 zombie, and at a factor of 3 it has 0 or 3.

use pz_core::WorldRng;

use super::options::{Distribution, PopulationOptions};
use super::tunables::{PopulationCurve, PopulationTunables};

/// P5: the factor of the population multiplier. 0 removes the outdoor population; small settings read as the floor.
pub fn curve_factor(
	curve: &PopulationCurve,
	setting: f64,
) -> f64 {
	if setting <= 0.0 {
		return 0.0;
	}
	if setting <= curve.knee {
		return curve.floor;
	}
	curve.floor * (setting / curve.knee).powf(curve.exponent)
}

/// P19: the multiplier of the world day, a straight line from the start multiplier to the peak multiplier at the peak day, then flat.
pub fn ramp_factor(
	options: &PopulationOptions,
	world_days: f64,
) -> f64 {
	let along = if options.peak_day > 0.0 {
		(world_days / options.peak_day).clamp(0.0, 1.0)
	} else {
		1.0
	};
	options.start_multiplier + (options.peak_multiplier - options.start_multiplier) * along
}

/// The number of zombies in a chunk that holds any: the curve times the ramp, never below 0.
pub fn group_factor(
	options: &PopulationOptions,
	tunables: &PopulationTunables,
	world_days: f64,
) -> f64 {
	let factor = curve_factor(&tunables.curve, options.population_multiplier)
		* ramp_factor(options, world_days);
	factor.max(0.0)
}

/// P2, P4: the chance that a chunk of this stored intensity holds a group of zombies, before the cell's spread.
pub fn group_chance(
	options: &PopulationOptions,
	tunables: &PopulationTunables,
	intensity: u8,
) -> f64 {
	match options.distribution {
		Distribution::Uniform => tunables.uniform_chance,
		Distribution::UrbanFocused => match intensity {
			0 => 0.0,
			value => {
				let last = tunables.chance_by_intensity.len() - 1;
				tunables.chance_by_intensity[usize::from(value - 1).min(last)]
			}
		},
	}
}

/// P2: a cell's own factor, drawn once, for the width of the totals beyond independent chunks.
pub fn cell_factor(
	spread: f64,
	rng: &mut WorldRng,
) -> f64 {
	let normal: f64 = (0..12).map(|_| rng.unit_f64()).sum::<f64>() - 6.0;
	(1.0 + spread * normal).clamp(0.5, 1.5)
}

/// The zombies of one chunk: nothing, or a group whose size is the factor rounded up or down by chance.
pub fn draw_group_size(
	chance: f64,
	factor: f64,
	rng: &mut WorldRng,
) -> u32 {
	if !rng.chance(chance.min(1.0)) {
		return 0;
	}
	let whole = factor.floor();
	let extra = u32::from(rng.chance(factor - whole));
	whole as u32 + extra
}

/// What a chunk is expected to hold: the chance times the factor. The refill of an emptied area compares with it.
pub fn expected_in_chunk(
	chance: f64,
	factor: f64,
	cell_factor: f64,
) -> f64 {
	(chance * cell_factor).min(1.0) * factor
}

#[cfg(test)]
mod tests {
	use super::*;

	fn tunables() -> PopulationTunables {
		PopulationTunables::default()
	}

	#[test]
	fn the_curve_is_flat_up_to_the_stock_setting_and_rises_three_fold_at_twice_it() {
		let curve = tunables().curve;
		assert_eq!(curve_factor(&curve, 0.0), 0.0);
		assert_eq!(curve_factor(&curve, 0.3), curve_factor(&curve, 0.65));
		let at_double = curve_factor(&curve, 1.3);
		assert!((at_double - 3.1).abs() < 0.1, "{at_double}");
	}

	#[test]
	fn the_ramp_follows_the_straight_line_of_p19() {
		// Expected from the spec's table: day 14 with peak multiplier 3 and peak day 28 gives 1 + 2 x 0.5.
		let options = PopulationOptions {
			peak_multiplier: 3.0,
			..PopulationOptions::default()
		};
		assert!((ramp_factor(&options, 14.0) - 2.0).abs() < 1e-9);
		assert!((ramp_factor(&options, 56.0) - 3.0).abs() < 1e-9);
		assert!((ramp_factor(&options, 0.0) - 1.0).abs() < 1e-9);
	}

	#[test]
	fn a_zero_peak_multiplier_on_the_peak_day_removes_the_outdoor_population() {
		let options = PopulationOptions {
			peak_multiplier: 0.0,
			..PopulationOptions::default()
		};
		assert_eq!(group_factor(&options, &tunables(), 28.0), 0.0);
	}

	#[test]
	fn the_group_chance_follows_the_stored_value_and_ignores_it_when_uniform() {
		let options = PopulationOptions::default();
		assert_eq!(group_chance(&options, &tunables(), 0), 0.0);
		assert_eq!(group_chance(&options, &tunables(), 1), 0.67);
		assert_eq!(group_chance(&options, &tunables(), 7), 0.44);
		let uniform = PopulationOptions {
			distribution: Distribution::Uniform,
			..PopulationOptions::default()
		};
		assert_eq!(group_chance(&uniform, &tunables(), 0), 0.175);
	}

	#[test]
	fn a_factor_of_three_gives_groups_of_three_or_none() {
		let mut rng = WorldRng::from_seed(5);
		let sizes: Vec<u32> = (0..200).map(|_| draw_group_size(0.6, 3.0, &mut rng)).collect();
		assert!(sizes.iter().all(|&size| size == 0 || size == 3));
		assert!(sizes.contains(&0) && sizes.contains(&3));
	}
}
