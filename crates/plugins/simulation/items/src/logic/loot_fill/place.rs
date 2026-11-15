//! Where a container stands, as far as the loot rules ask (spec: sim/loot-decay.md L1, L6, L12): its room, the tiles and zones round it and the zombie
//! density of its chunk. The world answers these; the rules hold no map.

use super::counters::RoomKey;

/// The room a container stands in.
#[derive(Debug, Clone, Copy)]
pub struct RoomRef<'a> {
	/// The room kind (`kitchen`, `bedroom`).
	pub name: &'a str,
	/// Which room it is, for the counters.
	pub key: RoomKey,
}

/// The surroundings of the container being filled.
pub trait FillPlace {
	/// The room of the container's square, none for a square in no room.
	fn room(&self) -> Option<RoomRef<'_>>;

	/// L6: whether the container's own square holds a tile of one of these names.
	fn square_holds_any_tile(
		&self,
		tiles: &[String],
	) -> bool;

	/// L6: whether the container's building holds a room of one of these names.
	fn building_has_any_room(
		&self,
		names: &[String],
	) -> bool;

	/// L6: whether the square lies in a zone whose type or name is one of these.
	fn in_any_zone(
		&self,
		names: &[String],
	) -> bool;

	/// L6: whether a square of the container's room other than its own holds a tile of one of these names.
	fn room_holds_any_tile(
		&self,
		tiles: &[String],
	) -> bool;

	/// L12: the zombie loot density of the chunk.
	fn zombie_density(&self) -> f32;
}
