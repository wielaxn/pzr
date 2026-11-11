//! The seen memory: which squares a player has seen, kept until their chunk unloads (spec `spec/render/vision.md` V20).
//!
//! A square is seen from the first update it is can-see, per local player and per level. The memory is a bit per square, kept
//! per chunk. In single player the bits are saved with the chunk and come back when the chunk loads; a dedicated server saves
//! none and a multiplayer client loses its memory when its chunks unload. This module holds the data and the list of chunks
//! whose bits changed; writing them is the save crate's job.

use std::collections::{BTreeMap, BTreeSet};

use pz_core::LocalPlayerId;
use pz_world::{ChunkPos, Level, LocalPos, SquarePos};

use crate::logic::field::SightField;

/// The seen bits of one chunk on one level for one player: bit `y * 8 + x`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChunkSeen(pub u64);

const CHUNK_SIDE: u8 = 8;

impl ChunkSeen {
	fn bit(local: LocalPos) -> u64 {
		1u64 << (u32::from(local.y) * u32::from(CHUNK_SIDE) + u32::from(local.x))
	}

	/// Whether the square at `local` is seen.
	pub fn is_seen(
		self,
		local: LocalPos,
	) -> bool {
		self.0 & ChunkSeen::bit(local) != 0
	}

	/// How many squares of the chunk are seen.
	pub fn count(self) -> u32 {
		self.0.count_ones()
	}
}

/// Which chunk, level and player a [`ChunkSeen`] belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SeenKey {
	pub player: LocalPlayerId,
	pub chunk: ChunkPos,
	pub level: Level,
}

/// One chunk's bits, for the save crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeenChange {
	pub key: SeenKey,
	pub seen: ChunkSeen,
}

/// The seen squares of all local players.
#[derive(Debug, Clone, Default)]
pub struct SeenMemory {
	chunks: BTreeMap<SeenKey, ChunkSeen>,
	changed: BTreeSet<SeenKey>,
}

impl SeenMemory {
	/// An empty memory.
	pub fn new() -> SeenMemory {
		SeenMemory::default()
	}

	/// Marks a square seen by a player. Returns whether it was new.
	pub fn mark_seen(
		&mut self,
		player: LocalPlayerId,
		pos: SquarePos,
	) -> bool {
		let key = SeenKey {
			player,
			chunk: pos.chunk(),
			level: pos.z,
		};
		let bit = ChunkSeen::bit(pos.local());
		let seen = self.chunks.entry(key).or_default();
		if seen.0 & bit != 0 {
			return false;
		}
		seen.0 |= bit;
		self.changed.insert(key);
		true
	}

	/// Marks every can-see square of a field seen by a player (V20). Returns how many squares were new.
	pub fn record(
		&mut self,
		player: LocalPlayerId,
		field: &SightField,
	) -> usize {
		field.can_see_squares().filter(|pos| self.mark_seen(player, *pos)).count()
	}

	/// Whether the player has seen the square.
	pub fn is_seen(
		&self,
		player: LocalPlayerId,
		pos: SquarePos,
	) -> bool {
		let key = SeenKey {
			player,
			chunk: pos.chunk(),
			level: pos.z,
		};
		self.chunks.get(&key).is_some_and(|seen| seen.is_seen(pos.local()))
	}

	/// The seen bits of one chunk on one level for a player (none seen when the memory holds nothing for it).
	pub fn chunk_bits(
		&self,
		player: LocalPlayerId,
		chunk: ChunkPos,
		level: Level,
	) -> ChunkSeen {
		let key = SeenKey {
			player,
			chunk,
			level,
		};
		self.chunks.get(&key).copied().unwrap_or_default()
	}

	/// Gives a chunk's bits back when it loads again (single player, from the save). Replaces what is held and is not a change.
	pub fn restore(
		&mut self,
		key: SeenKey,
		seen: ChunkSeen,
	) {
		self.chunks.insert(key, seen);
		self.changed.remove(&key);
	}

	/// The chunks whose bits changed since the last call, in key order, for the save crate. A server never calls this.
	pub fn take_changes(&mut self) -> Vec<SeenChange> {
		let changed = std::mem::take(&mut self.changed);
		changed
			.into_iter()
			.filter_map(|key| {
				self.chunks.get(&key).map(|seen| SeenChange {
					key,
					seen: *seen,
				})
			})
			.collect()
	}

	/// Forgets the memory of a chunk that unloads, on every level and for every player. Returns the bits that had changed and
	/// were not yet taken, so that the caller can save them first.
	pub fn unload_chunk(
		&mut self,
		chunk: ChunkPos,
	) -> Vec<SeenChange> {
		let keys: Vec<SeenKey> =
			self.chunks.keys().filter(|key| key.chunk == chunk).copied().collect();
		let mut unsaved = Vec::new();
		for key in keys {
			if let Some(seen) = self.chunks.remove(&key)
				&& self.changed.remove(&key)
			{
				unsaved.push(SeenChange {
					key,
					seen,
				});
			}
		}
		unsaved
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_world::SquareArea;

	const ONE: LocalPlayerId = LocalPlayerId(0);
	const TWO: LocalPlayerId = LocalPlayerId(1);

	#[test]
	fn v20_a_square_stays_seen_and_each_player_and_level_has_a_memory_of_its_own() {
		let mut memory = SeenMemory::new();
		let pos = SquarePos::new(10, 20, 0);
		assert!(!memory.is_seen(ONE, pos));
		assert!(memory.mark_seen(ONE, pos));
		assert!(!memory.mark_seen(ONE, pos), "the second sight is not new");
		assert!(memory.is_seen(ONE, pos));
		assert!(!memory.is_seen(TWO, pos));
		assert!(!memory.is_seen(ONE, SquarePos::new(10, 20, 1)));
		assert!(!memory.is_seen(ONE, SquarePos::new(11, 20, 0)));
	}

	#[test]
	fn v20_a_chunks_bits_are_read_whole() {
		let mut memory = SeenMemory::new();
		memory.mark_seen(ONE, SquarePos::new(9, 17, 0));
		memory.mark_seen(ONE, SquarePos::new(10, 17, 0));
		let bits = memory.chunk_bits(ONE, SquarePos::new(9, 17, 0).chunk(), 0);
		assert_eq!(bits.count(), 2);
		assert!(bits.is_seen(SquarePos::new(9, 17, 0).local()));
		assert_eq!(
			memory.chunk_bits(TWO, SquarePos::new(9, 17, 0).chunk(), 0),
			ChunkSeen::default()
		);
	}

	#[test]
	fn v20_recording_a_field_marks_its_can_see_squares_only() {
		let area = SquareArea::new((0, 0), (4, 4));
		let mut field = SightField::blind(area, 0);
		field.set_could_see(1, 1);
		field.see_everything();
		let mut memory = SeenMemory::new();
		assert_eq!(memory.record(ONE, &field), 16);
		assert_eq!(memory.record(ONE, &field), 0);
		let mut only_could = SightField::blind(area, 0);
		only_could.set_could_see(2, 2);
		assert_eq!(SeenMemory::new().record(ONE, &only_could), 0);
	}

	#[test]
	fn v20_changed_chunks_are_listed_once_for_saving_and_a_restored_chunk_is_not_a_change() {
		let mut memory = SeenMemory::new();
		memory.mark_seen(ONE, SquarePos::new(1, 1, 0));
		memory.mark_seen(ONE, SquarePos::new(2, 1, 0));
		memory.mark_seen(ONE, SquarePos::new(9, 1, 0));
		let changes = memory.take_changes();
		assert_eq!(changes.len(), 2);
		assert_eq!(changes[0].key.chunk, (0, 0));
		assert_eq!(changes[0].seen.count(), 2);
		assert_eq!(changes[1].key.chunk, (1, 0));
		assert!(memory.take_changes().is_empty());
		let key = SeenKey {
			player: ONE,
			chunk: (5, 5),
			level: 0,
		};
		memory.restore(key, ChunkSeen(0b101));
		assert!(memory.take_changes().is_empty());
		assert!(memory.is_seen(ONE, SquarePos::new(40, 40, 0)));
		assert!(memory.is_seen(ONE, SquarePos::new(42, 40, 0)));
		assert!(!memory.is_seen(ONE, SquarePos::new(41, 40, 0)));
	}

	#[test]
	fn v20_a_chunk_that_unloads_is_forgotten_and_its_unsaved_bits_come_back() {
		let mut memory = SeenMemory::new();
		memory.mark_seen(ONE, SquarePos::new(1, 1, 0));
		memory.mark_seen(ONE, SquarePos::new(20, 20, 0));
		let saved = memory.take_changes();
		assert_eq!(saved.len(), 2);
		memory.mark_seen(TWO, SquarePos::new(2, 2, 0));
		let unsaved = memory.unload_chunk((0, 0));
		assert_eq!(unsaved.len(), 1);
		assert_eq!(unsaved[0].key.player, TWO);
		assert!(!memory.is_seen(ONE, SquarePos::new(1, 1, 0)));
		assert!(memory.is_seen(ONE, SquarePos::new(20, 20, 0)));
		assert!(memory.unload_chunk((0, 0)).is_empty());
	}
}
