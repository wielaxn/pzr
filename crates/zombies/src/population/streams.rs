//! The named random streams of the population (time-and-determinism rule 2).
//!
//! Every rule draws from its own stream, keyed by what it is about (a chunk, a cell, a load count), never by the order the
//! work happens in. Two runs with the same seed and the same loads give the same zombies.

use pz_core::WorldRng;
use pz_world::view::ChunkPos;

/// The rules that draw random numbers.
#[derive(Debug, Clone, Copy)]
pub(super) enum Stream {
	/// The zombies of a chunk made for the first time.
	FirstLoad,
	/// The room groups of a building.
	Indoor,
	/// The records of a chunk made real again.
	Restore,
	/// The rearrangement of an area that was away.
	Rearrange,
	/// The population's spread of a cell.
	CellSpread,
	/// Console events and called hordes.
	Events,
}

const STREAM_SALT: u64 = 0x9E37_79B9_7F4A_7C15;

/// The generator of one rule for one subject; `repeat` separates the second load of a chunk from the first.
pub(super) fn stream(seed: u64, which: Stream, subject: u64, repeat: u64) -> WorldRng {
	let tag = (which as u64 + 1).wrapping_mul(STREAM_SALT);
	WorldRng::for_stream(
		seed ^ tag,
		subject.rotate_left(17) ^ repeat.wrapping_mul(STREAM_SALT),
	)
}

/// A number for a chunk that differs from every other chunk's.
pub(super) fn chunk_key(chunk: ChunkPos) -> u64 {
	(u64::from(chunk.0 as u32) << 32) | u64::from(chunk.1 as u32)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_same_subject_gives_the_same_draws_and_another_subject_other_draws() {
		let first = stream(7, Stream::FirstLoad, chunk_key((3, 4)), 0).next_u64();
		assert_eq!(
			first,
			stream(7, Stream::FirstLoad, chunk_key((3, 4)), 0).next_u64()
		);
		assert_ne!(
			first,
			stream(7, Stream::FirstLoad, chunk_key((4, 3)), 0).next_u64()
		);
		assert_ne!(
			first,
			stream(7, Stream::Restore, chunk_key((3, 4)), 0).next_u64()
		);
		assert_ne!(
			first,
			stream(7, Stream::FirstLoad, chunk_key((3, 4)), 1).next_u64()
		);
	}
}
