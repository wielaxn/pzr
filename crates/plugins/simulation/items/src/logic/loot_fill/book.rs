//! The state a world keeps for its loot fills: the stream of draws and the counters of the rooms.

use pz_core::WorldRng;

use super::counters::RoomCounters;

/// The index of the stream of loot draws among the streams derived from a world seed.
const LOOT_DRAWS_STREAM: u64 = 4;

/// The draws and room counters of one world's loot.
#[derive(Debug, Clone)]
pub struct LootBook {
	pub(crate) rng: WorldRng,
	pub(crate) counters: RoomCounters,
}

impl Default for LootBook {
	fn default() -> LootBook {
		LootBook::seeded(0)
	}
}

impl LootBook {
	/// A book whose draws follow from the world's seed.
	pub fn seeded(world_seed: u64) -> LootBook {
		LootBook {
			rng: WorldRng::for_stream(world_seed, LOOT_DRAWS_STREAM),
			counters: RoomCounters::default(),
		}
	}

	/// The counters of the rooms.
	pub fn counters(&self) -> &RoomCounters {
		&self.counters
	}

	/// The counters of the rooms, to change them.
	pub fn counters_mut(&mut self) -> &mut RoomCounters {
		&mut self.counters
	}
}
