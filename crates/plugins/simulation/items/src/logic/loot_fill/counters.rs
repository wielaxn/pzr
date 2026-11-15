//! How often each named list was used in each room (spec: sim/loot-decay.md L6): in memory only, never saved (loot-spawning LT24).

use std::collections::HashMap;

/// The identity of a room for its counters: the room's id on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RoomKey(pub i64);

/// The counters of every room.
#[derive(Debug, Clone, Default)]
pub struct RoomCounters {
	by_room: HashMap<RoomKey, HashMap<String, u32>>,
}

impl RoomCounters {
	/// How many times the room used the list.
	pub fn used(
		&self,
		room: RoomKey,
		list: &str,
	) -> u32 {
		self.by_room.get(&room).and_then(|lists| lists.get(list)).copied().unwrap_or(0)
	}

	/// The room used the list once more.
	pub fn count_use(
		&mut self,
		room: RoomKey,
		list: &str,
	) {
		*self.by_room.entry(room).or_default().entry(list.to_owned()).or_insert(0) += 1;
	}

	/// Forgets every counter (a world loaded again starts with all at 0).
	pub fn clear(&mut self) {
		self.by_room.clear();
	}
}
