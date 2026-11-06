//! The layered lattice noise under the erosion rules (spec `spec/data/erosion.md`, R4): Ken Perlin's public
//! permutation, a quintic fade, and three layers added up. All arithmetic is in 32-bit floats, in the order the spec
//! gives, because the results are compared bit for bit.

/// Entries of the permutation.
pub const PERMUTATION_LENGTH: usize = 256;
/// The lattice cell repeats every 255 cells, not 256 (R4).
const CELL_PERIOD: i64 = 255;
/// The largest corner value, used to bring the sum to 0..1.
const LARGEST_CORNER: f32 = 255.0;

/// One layer of a layered noise: a seed from 0 to 255, a frequency and a weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseLayer {
	pub seed: u8,
	pub frequency: f32,
	pub weight: f32,
}

/// The permutation of one layer: Perlin's permutation turned by the layer's seed and written twice (R4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lattice {
	permutation: [u8; PERMUTATION_LENGTH],
	lookup: [u8; 2 * PERMUTATION_LENGTH],
}

impl Lattice {
	/// `lookup[(seed + i) mod 256] = permutation[i]`, and the second half repeats the first.
	pub fn new(permutation: &[u8; PERMUTATION_LENGTH], seed: u8) -> Lattice {
		let mut lookup = [0u8; 2 * PERMUTATION_LENGTH];
		for (index, &value) in permutation.iter().enumerate() {
			let slot = (usize::from(seed) + index) % PERMUTATION_LENGTH;
			lookup[slot] = value;
			lookup[PERMUTATION_LENGTH + slot] = value;
		}
		Lattice {
			permutation: *permutation,
			lookup,
		}
	}

	fn corner(&self, x_cell: usize, y_cell: usize) -> f32 {
		let column = usize::from(self.lookup[x_cell]) + y_cell;
		f32::from(self.permutation[usize::from(self.lookup[column])])
	}

	/// The layer's value at the float position (x, y), from 0 to 255.
	fn sample(&self, x: f32, y: f32, frequency: f32) -> f32 {
		let (scaled_x, scaled_y) = (x * frequency, y * frequency);
		let (x_cell, y_cell) = (cell(scaled_x), cell(scaled_y));
		let smooth_x = fade(scaled_x - scaled_x.floor());
		let smooth_y = fade(scaled_y - scaled_y.floor());
		let a = self.corner(x_cell, y_cell);
		let b = self.corner(x_cell + 1, y_cell);
		let c = self.corner(x_cell, y_cell + 1);
		let d = self.corner(x_cell + 1, y_cell + 1);
		lerp(smooth_y, lerp(smooth_x, a, b), lerp(smooth_x, c, d))
	}
}

/// A layered noise: layers added in order, each with its own lattice.
#[derive(Debug, Clone, PartialEq)]
pub struct LayeredNoise {
	layers: Vec<(Lattice, NoiseLayer)>,
}

impl LayeredNoise {
	/// A noise of the given layers over Perlin's permutation.
	pub fn new(permutation: &[u8; PERMUTATION_LENGTH], layers: &[NoiseLayer]) -> LayeredNoise {
		LayeredNoise {
			layers: layers
				.iter()
				.map(|layer| (Lattice::new(permutation, layer.seed), *layer))
				.collect(),
		}
	}

	/// The noise at (x, y), from 0 to 1: the weighted sum of the layers over the sum of the weights, over 255.
	pub fn at(&self, x: f32, y: f32) -> f32 {
		let mut total = 0.0f32;
		let mut sum = 0.0f32;
		for (lattice, layer) in &self.layers {
			total += layer.weight;
			sum += lattice.sample(x, y, layer.frequency) * layer.weight;
		}
		if total == 0.0 {
			return 0.0;
		}
		(sum / total) / LARGEST_CORNER
	}
}

/// The lattice cell of a scaled coordinate: the whole part, taken modulo 255 (R4). A negative coordinate wraps the
/// same way instead of failing; the stock map has none.
fn cell(scaled: f32) -> usize {
	(scaled.trunc() as i64).rem_euclid(CELL_PERIOD) as usize
}

/// `t * t * t * (t * (t * 6 - 15) + 10)`, multiplied out left to right.
fn fade(t: f32) -> f32 {
	t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(t: f32, from: f32, to: f32) -> f32 {
	from + t * (to - from)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The identity permutation: each lattice value is its own index, so corner values can be worked out by hand.
	fn identity() -> [u8; PERMUTATION_LENGTH] {
		std::array::from_fn(|index| index as u8)
	}

	fn single_layer(seed: u8, frequency: f32, weight: f32) -> LayeredNoise {
		LayeredNoise::new(
			&identity(),
			&[NoiseLayer {
				seed,
				frequency,
				weight,
			}],
		)
	}

	#[test]
	fn at_a_cell_corner_the_value_is_the_corner_looked_up_twice() {
		// Seed 0, identity permutation: corner (3, 4) is lookup[lookup[3] + 4] = 7.
		let noise = single_layer(0, 1.0, 1.0);
		assert_eq!(noise.at(3.0, 4.0), 7.0 / 255.0);
	}

	#[test]
	fn the_seed_turns_the_lookup() {
		// Seed 10: lookup[k] = k - 10 (mod 256). Corner (20, 5): lookup[20] = 10, 10 + 5 = 15, lookup[15] = 5.
		let noise = single_layer(10, 1.0, 1.0);
		assert_eq!(noise.at(20.0, 5.0), 5.0 / 255.0);
	}

	#[test]
	fn halfway_between_two_corners_the_quintic_fade_gives_the_middle() {
		// Corners (0, 0) = 0 and (1, 0) = 1, fade(0.5) = 0.5.
		let noise = single_layer(0, 1.0, 1.0);
		assert_eq!(noise.at(0.5, 0.0), 0.5 / 255.0);
	}

	#[test]
	fn the_frequency_scales_the_position() {
		let noise = single_layer(0, 2.0, 1.0);
		assert_eq!(noise.at(1.5, 2.0), single_layer(0, 1.0, 1.0).at(3.0, 4.0));
	}

	#[test]
	fn the_cell_repeats_every_255_not_256() {
		let noise = single_layer(0, 1.0, 1.0);
		assert_eq!(noise.at(255.0, 3.0), noise.at(0.0, 3.0));
		assert_eq!(noise.at(3.0, 255.0), noise.at(3.0, 0.0));
		assert_ne!(noise.at(256.0, 3.0), noise.at(0.0, 3.0));
	}

	#[test]
	fn layers_are_averaged_by_their_weights() {
		let layers = [
			NoiseLayer {
				seed: 0,
				frequency: 1.0,
				weight: 1.0,
			},
			NoiseLayer {
				seed: 10,
				frequency: 1.0,
				weight: 3.0,
			},
		];
		let noise = LayeredNoise::new(&identity(), &layers);
		// Layer 0 at (3, 4) is 7; layer 1 (seed 10): lookup[3] = 249, 249 + 4 = 253, lookup[253] = 243.
		// (7 * 1 + 243 * 3) / 4 = 184.
		assert_eq!(noise.at(3.0, 4.0), 184.0 / 255.0);
	}

	#[test]
	fn values_stay_between_zero_and_one() {
		let permutation: [u8; PERMUTATION_LENGTH] =
			std::array::from_fn(|i| ((i * 7 + 3) % 256) as u8);
		let layers = [
			NoiseLayer {
				seed: 16,
				frequency: 0.5,
				weight: 3.0,
			},
			NoiseLayer {
				seed: 32,
				frequency: 2.0,
				weight: 5.0,
			},
			NoiseLayer {
				seed: 64,
				frequency: 5.0,
				weight: 8.0,
			},
		];
		let noise = LayeredNoise::new(&permutation, &layers);
		for step in 0..2000 {
			let value = noise.at(step as f32 * 0.37, step as f32 * 1.13);
			assert!((0.0..=1.0).contains(&value), "{value} at step {step}");
		}
	}

	#[test]
	fn odd_positions_and_empty_layers_do_not_panic() {
		let noise = single_layer(255, 8.0, 2.0);
		for (x, y) in [
			(-5.5, 3.0),
			(f32::NAN, 0.0),
			(f32::INFINITY, -1.0),
			(1.0e12, -1.0e12),
		] {
			let _ = noise.at(x, y);
		}
		let empty = LayeredNoise::new(&identity(), &[]);
		assert_eq!(empty.at(1.0, 2.0), 0.0);
	}
}
