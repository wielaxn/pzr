//! The pseudo-random generator the weather draws from: the JDK's documented 48-bit linear congruential generator (spec weather WP-R). The
//! stock seeds one with the date and two of the world's offsets, so a world's periods and fog days are the same on every machine; drawing in
//! the same order gives the stock's forecast for a loaded stock world.

const MULTIPLIER: u64 = 0x5_DEEC_E66D;
const ADDEND: u64 = 0xB;
const MASK_48_BITS: u64 = (1 << 48) - 1;
const SEED_BITS: u32 = 48;
const FLOAT_BITS: u32 = 24;
const INT_BITS: u32 = 31;

/// A generator seeded with one whole number.
#[derive(Debug, Clone)]
pub struct JavaRandom {
	state: u64,
}

impl JavaRandom {
	pub fn new(seed: i64) -> JavaRandom {
		JavaRandom {
			state: (seed as u64 ^ MULTIPLIER) & MASK_48_BITS,
		}
	}

	/// The next `bits` random bits (at most 32), as the generator's sign-extended 32-bit value.
	fn next_bits(
		&mut self,
		bits: u32,
	) -> i32 {
		self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(ADDEND) & MASK_48_BITS;
		(self.state >> (SEED_BITS - bits)) as u32 as i32
	}

	/// A whole number from 0 up to but not including `bound` (above 0).
	pub fn next_int(
		&mut self,
		bound: i32,
	) -> i32 {
		if (bound as u32).is_power_of_two() {
			return ((i64::from(bound) * i64::from(self.next_bits(INT_BITS))) >> INT_BITS) as i32;
		}
		loop {
			let bits = self.next_bits(INT_BITS);
			let value = bits % bound;
			if bits - value + (bound - 1) >= 0 {
				return value;
			}
		}
	}

	/// A number from 0 up to but not including 1, in 24 bits.
	pub fn next_float(&mut self) -> f32 {
		self.next_bits(FLOAT_BITS) as f32 / (1u32 << FLOAT_BITS) as f32
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_first_draws_of_seed_42_are_the_documented_ones() {
		let mut random = JavaRandom::new(42);
		assert_eq!(random.next_int(100), 30);
		assert_eq!(random.next_int(100), 63);
		assert_eq!(random.next_int(100), 48);
	}

	#[test]
	fn the_first_float_of_seed_42_is_the_documented_one() {
		assert_eq!(JavaRandom::new(42).next_float(), 0.727_563_7);
	}

	#[test]
	fn a_float_is_in_the_unit_range() {
		let mut random = JavaRandom::new(-7);
		for _ in 0..1000 {
			let value = random.next_float();
			assert!((0.0..1.0).contains(&value));
		}
	}
}
