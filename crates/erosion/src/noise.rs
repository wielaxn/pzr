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
mod tests;
