//! A cheap hash for the cache key of a chunk level: three small integers, hashed with one multiply each. The standard hasher is
//! built for keys an attacker may choose and costs several times as much; a cache lookup is made for every square the finder reads.
//! The hash never decides an answer (the cache is only looked up by key), so a different hasher changes no result.

use std::hash::{BuildHasherDefault, Hasher};

// pzr:opt D002 the finder's chunk cache is keyed by a cheap integer hash, not the standard hasher; answers unchanged (nav_paths)
/// The multiplier of the mixing step (a 64-bit odd constant with well-spread bits).
const MIX: u64 = 0x517c_c1b7_2722_0a95;
/// Bits the running hash is rotated by before each new value is folded in.
const ROTATION: u32 = 5;

/// Hashes the integers of a chunk key.
#[derive(Default)]
pub struct ChunkKeyHasher(u64);

impl ChunkKeyHasher {
	fn fold(
		&mut self,
		value: u64,
	) {
		self.0 = (self.0.rotate_left(ROTATION) ^ value).wrapping_mul(MIX);
	}
}

impl Hasher for ChunkKeyHasher {
	fn write(
		&mut self,
		bytes: &[u8],
	) {
		for byte in bytes {
			self.fold(u64::from(*byte));
		}
	}

	fn write_i32(
		&mut self,
		value: i32,
	) {
		self.fold(u64::from(value as u32));
	}

	fn finish(&self) -> u64 {
		self.0
	}
}

/// The builder the cache's map is made with.
pub type ChunkKeyBuild = BuildHasherDefault<ChunkKeyHasher>;

#[cfg(test)]
mod tests {
	use std::collections::HashMap;

	use super::*;

	#[test]
	fn a_map_with_this_hasher_finds_what_it_keeps() {
		let mut map: HashMap<((i32, i32), i32), u32, ChunkKeyBuild> = HashMap::default();
		for x in -5..5 {
			for y in -5..5 {
				map.insert(((x, y), 0), (x * 10 + y) as u32);
			}
		}
		assert_eq!(map.len(), 100);
		assert_eq!(map.get(&((-3, 4), 0)), Some(&((-30 + 4) as u32)));
		assert_eq!(map.get(&((9, 9), 0)), None);
	}
}
