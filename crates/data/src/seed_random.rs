//! The seeded number generator the original uses wherever a world is made from a seed text: the linear
//! congruential generator of Java's `java.util.Random` (public documentation of that class) and the hash of a
//! text (public documentation of `String.hashCode`).
//!
//! It exists to reproduce the original's worlds exactly from the same seed text (basement placement, zombie
//! intensity noise). Gameplay randomness that need not match uses `pz_core::WorldRng` instead.

/// The generator's multiplier, increment and 48-bit state mask.
const MULTIPLIER: u64 = 0x5_DEEC_E66D;
const INCREMENT: u64 = 0xB;
const STATE_BITS: u32 = 48;
const STATE_MASK: u64 = (1 << STATE_BITS) - 1;
/// Bits of the random number a bounded draw works with.
const DRAW_BITS: u32 = 31;

/// A text turned into the signed 32-bit number `31 * h + c` over its UTF-16 code units.
pub fn text_hash(text: &str) -> i32 {
	text.encode_utf16().fold(0i32, |hash, unit| {
		hash.wrapping_mul(31).wrapping_add(i32::from(unit))
	})
}

/// A seeded generator with the draws the data rules use.
#[derive(Debug, Clone)]
pub struct SeedRandom {
	state: u64,
}

impl SeedRandom {
	/// Starts from a 64-bit seed.
	pub fn from_seed(seed: i64) -> SeedRandom {
		SeedRandom {
			state: (seed as u64 ^ MULTIPLIER) & STATE_MASK,
		}
	}

	/// Starts from a seed text: its hash, sign-extended to 64 bits.
	pub fn from_seed_text(text: &str) -> SeedRandom {
		SeedRandom::from_seed(i64::from(text_hash(text)))
	}

	/// Restarts from a 64-bit seed.
	pub fn set_seed(&mut self, seed: i64) {
		*self = SeedRandom::from_seed(seed);
	}

	/// The next `bits` (1 to 32) high bits of the state, as a signed 32-bit number.
	pub fn next_bits(&mut self, bits: u32) -> i32 {
		self.state = (self.state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT)) & STATE_MASK;
		(self.state >> (STATE_BITS - bits.min(32))) as u32 as i32
	}

	/// A whole number from 0 up to but not including `bound`, uniformly. A bound below 1 gives 0.
	pub fn next_below(&mut self, bound: i32) -> i32 {
		if bound <= 0 {
			return 0;
		}
		if bound.cast_unsigned().is_power_of_two() {
			return ((i64::from(bound) * i64::from(self.next_bits(DRAW_BITS))) >> DRAW_BITS) as i32;
		}
		loop {
			let bits = self.next_bits(DRAW_BITS);
			let value = bits % bound;
			if bits.wrapping_sub(value).wrapping_add(bound - 1) >= 0 {
				return value;
			}
		}
	}

	/// A number from 0 (included) to 1 (excluded) with 53 random bits.
	pub fn next_unit(&mut self) -> f64 {
		let high = i64::from(self.next_bits(26)) << 27;
		let low = i64::from(self.next_bits(27));
		(high + low) as f64 * (1.0 / (1u64 << 53) as f64)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_hash_of_a_text_follows_the_documented_formula() {
		assert_eq!(text_hash(""), 0);
		assert_eq!(text_hash("a"), 97);
		assert_eq!(text_hash("ab"), 97 * 31 + 98);
		// 31-based hash of a long text wraps in 32 bits.
		assert_eq!(text_hash("Hello, World!"), 1_498_789_909);
		assert_eq!(text_hash("pzr"), 111_528);
		// A character outside the basic plane is two code units.
		assert_eq!(text_hash("\u{1F600}"), 0xD83D * 31 + 0xDE00);
	}

	#[test]
	fn a_seeded_generator_gives_the_documented_first_numbers() {
		// Expected values from the reference reader tools/oracle/pzmap_noise.py (checked against the original).
		let mut random = SeedRandom::from_seed(42);
		let drawn: Vec<i32> = (0..5).map(|_| random.next_below(100)).collect();
		assert_eq!(drawn, [30, 63, 48, 84, 70]);
		let mut random = SeedRandom::from_seed(42);
		assert_eq!(random.next_bits(31), 1_562_431_130);
		let mut texted = SeedRandom::from_seed_text("pzr");
		let drawn: Vec<i32> = (0..5).map(|_| texted.next_below(7)).collect();
		assert_eq!(drawn, [3, 6, 6, 2, 0]);
	}

	#[test]
	fn a_power_of_two_bound_and_the_unit_draw_stay_in_range() {
		let mut random = SeedRandom::from_seed_text("pzr");
		for _ in 0..1000 {
			assert!((0..16).contains(&random.next_below(16)));
			let unit = random.next_unit();
			assert!((0.0..1.0).contains(&unit));
		}
		assert_eq!(random.next_below(0), 0);
		assert_eq!(random.next_below(-5), 0);
		assert_eq!(random.next_below(1), 0);
	}
}
