//! The weather layer's own random numbers: a small generator seeded by the layer, so a picture made twice from the same seed is the same
//! picture. The positions, sizes and colours of the particles are not the world's (spec weather-draw.md, "Randomness").

/// A xorshift generator.
#[derive(Debug, Clone)]
pub struct WeatherRandom {
	state: u64,
}

const XORSHIFT_SEED_FIX: u64 = 0x9E37_79B9_7F4A_7C15;
const UNIT_BITS: u32 = 24;

impl WeatherRandom {
	pub fn seeded(seed: u64) -> WeatherRandom {
		WeatherRandom {
			state: seed.wrapping_mul(XORSHIFT_SEED_FIX) | 1,
		}
	}

	fn next_bits(&mut self) -> u64 {
		let mut x = self.state;
		x ^= x >> 12;
		x ^= x << 25;
		x ^= x >> 27;
		self.state = x;
		x.wrapping_mul(0x2545_F491_4F6C_DD1D)
	}

	/// A number from 0 up to, not including, 1.
	pub fn unit(&mut self) -> f32 {
		(self.next_bits() >> (64 - UNIT_BITS)) as f32 / (1u32 << UNIT_BITS) as f32
	}

	/// A number from `low` up to `high`.
	pub fn between(
		&mut self,
		low: f32,
		high: f32,
	) -> f32 {
		low + (high - low) * self.unit()
	}

	/// A whole number from 0 up to, not including, `count`.
	pub fn below(
		&mut self,
		count: u32,
	) -> u32 {
		((self.unit() * count as f32) as u32).min(count.saturating_sub(1))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_same_seed_gives_the_same_numbers() {
		let (mut a, mut b) = (WeatherRandom::seeded(7), WeatherRandom::seeded(7));
		assert_eq!(a.unit(), b.unit());
		assert_eq!(a.below(10), b.below(10));
	}

	#[test]
	fn numbers_stay_inside_their_range() {
		let mut random = WeatherRandom::seeded(1);
		for _ in 0..1000 {
			let value = random.between(0.25, 0.75);
			assert!((0.25..0.75).contains(&value));
			assert!(random.below(7) < 7);
		}
	}
}
