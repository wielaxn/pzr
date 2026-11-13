//! The four noise offsets a world draws when it is made (spec calendar-climate C1): where in the noise the air mass, the humidity and the wind
//! of this world are read.

use pz_core::WorldRng;

/// C1: the ranges of the four offsets, each from the first to the last value it can take.
const OFFSET_A_RANGE: (i64, i64) = (0, 7999);
const OFFSET_B_RANGE: (i64, i64) = (8000, 15999);
const OFFSET_C_RANGE: (i64, i64) = (-8000, -1);
const OFFSET_D_RANGE: (i64, i64) = (-16000, -8001);

/// The four per-world noise offsets (`getSimplexOffsetA` to `D`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseOffsets {
	pub a: f64,
	pub b: f64,
	pub c: f64,
	pub d: f64,
}

impl NoiseOffsets {
	/// Draws the four offsets, uniform whole numbers in their ranges (C1: statistical, the stock's generator cannot be pinned).
	pub fn draw(rng: &mut WorldRng) -> NoiseOffsets {
		let mut one = |(low, high): (i64, i64)| {
			rng.int_in_range(low, high).expect("the offset ranges are not empty") as f64
		};
		NoiseOffsets {
			a: one(OFFSET_A_RANGE),
			b: one(OFFSET_B_RANGE),
			c: one(OFFSET_C_RANGE),
			d: one(OFFSET_D_RANGE),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn every_draw_is_a_whole_number_in_its_range() {
		let mut rng = WorldRng::from_seed(7);
		for _ in 0..500 {
			let offsets = NoiseOffsets::draw(&mut rng);
			assert!((0.0..8000.0).contains(&offsets.a) && offsets.a.fract() == 0.0);
			assert!((8000.0..16000.0).contains(&offsets.b));
			assert!((-8000.0..0.0).contains(&offsets.c));
			assert!((-16000.0..-8000.0).contains(&offsets.d));
		}
	}
}
