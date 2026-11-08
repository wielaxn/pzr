//! A fast hash for the keys the renderer looks up thousands of times per picture (square positions, sprite names).
//!
//! The standard library's default hash is built to resist attacks, which costs several times what a multiply and a rotate cost; these
//! keys come from the game's own data, not from a stranger, so the cheaper hash is enough.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

const MULTIPLIER: u64 = 0x517c_c1b7_2722_0a95;
const ROTATION: u32 = 5;

/// Folds each word into the state with a rotate, an xor and a multiply.
#[derive(Default, Clone, Copy)]
pub struct FastHasher {
	state: u64,
}

impl FastHasher {
	fn fold(
		&mut self,
		word: u64,
	) {
		self.state = (self.state.rotate_left(ROTATION) ^ word).wrapping_mul(MULTIPLIER);
	}
}

impl Hasher for FastHasher {
	fn write(
		&mut self,
		bytes: &[u8],
	) {
		let (words, remainder) = bytes.as_chunks::<8>();
		for word in words {
			self.fold(u64::from_le_bytes(*word));
		}
		for &byte in remainder {
			self.fold(u64::from(byte));
		}
	}

	fn write_u8(
		&mut self,
		value: u8,
	) {
		self.fold(u64::from(value));
	}

	fn write_u32(
		&mut self,
		value: u32,
	) {
		self.fold(u64::from(value));
	}

	fn write_i32(
		&mut self,
		value: i32,
	) {
		self.fold(value as u32 as u64);
	}

	fn write_u64(
		&mut self,
		value: u64,
	) {
		self.fold(value);
	}

	fn write_usize(
		&mut self,
		value: usize,
	) {
		self.fold(value as u64);
	}

	fn finish(&self) -> u64 {
		self.state
	}
}

/// A hash map with the fast hash.
pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_fast_map_keeps_and_finds_square_positions_and_names() {
		let mut squares: FastMap<(i32, i32, i32), u32> = FastMap::default();
		for x in 0..50 {
			for y in 0..50 {
				squares.insert((x, y, 0), (x * 50 + y) as u32);
			}
		}
		assert_eq!(squares.len(), 2500);
		assert_eq!(squares[&(7, 9, 0)], 359);
		let mut names: FastMap<String, u8> = FastMap::default();
		names.insert("walls_01_3".to_owned(), 1);
		assert_eq!(names.get("walls_01_3"), Some(&1));
		assert_eq!(names.get("walls_01_4"), None);
	}
}
