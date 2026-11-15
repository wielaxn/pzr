//! Where the container being filled stands, read from the map (loot-decay.md L1, L6): its room, the tiles of its square and of its room, the rooms
//! of its building and the zones round it.

use pz_items::loot_fill::{FillPlace, RoomKey, RoomRef};
use pz_world::{SharedTerrain, SquarePos};

use crate::support::client::ClientState;
use crate::support::map_squares::position_of;
use crate::support::target::Square;

/// The surroundings of a container whose square is on the map.
pub struct MapPlace<'a> {
	terrain: SharedTerrain,
	client: &'a ClientState,
	square: Square,
	room_name: Option<String>,
	room_id: i64,
}

impl<'a> MapPlace<'a> {
	/// The place of a container on `square`, read from the map.
	pub fn new(
		terrain: SharedTerrain,
		client: &'a ClientState,
		square: Square,
	) -> MapPlace<'a> {
		let (room_name, room_id) = {
			let world = terrain.read();
			match world.room_at(position_of(square)) {
				Some(room) => (Some(room.name.clone()), room.id),
				None => (None, 0),
			}
		};
		MapPlace {
			terrain,
			client,
			square,
			room_name,
			room_id,
		}
	}

	/// The name of the room, for the event.
	pub fn room_name(&self) -> Option<&str> {
		self.room_name.as_deref()
	}

	fn sprites_on(
		&self,
		position: SquarePos,
	) -> Vec<String> {
		let world = self.terrain.read();
		let Some(found) = world.square(position) else {
			return Vec::new();
		};
		found.objects().map(|object| world.tiles().name(object.sprite()).to_owned()).collect()
	}
}

impl FillPlace for MapPlace<'_> {
	fn room(&self) -> Option<RoomRef<'_>> {
		self.room_name.as_deref().map(|name| RoomRef {
			name,
			key: RoomKey(self.room_id),
		})
	}

	fn square_holds_any_tile(
		&self,
		tiles: &[String],
	) -> bool {
		self.sprites_on(position_of(self.square)).iter().any(|sprite| tiles.contains(sprite))
	}

	fn building_has_any_room(
		&self,
		names: &[String],
	) -> bool {
		let world = self.terrain.read();
		let Some(building) = world.building_at(position_of(self.square)) else {
			return false;
		};
		world.rooms_of_building(building).any(|room| names.contains(&room.name))
	}

	fn in_any_zone(
		&self,
		names: &[String],
	) -> bool {
		let zones = self.client.zones.borrow();
		zones.zones().iter().any(|zone| {
			zone.z == self.square.z
				&& zone.x <= self.square.x
				&& self.square.x < zone.x + zone.width
				&& zone.y <= self.square.y
				&& self.square.y < zone.y + zone.height
				&& (names.contains(&zone.type_name) || names.contains(&zone.name))
		})
	}

	fn room_holds_any_tile(
		&self,
		tiles: &[String],
	) -> bool {
		let squares: Vec<(i32, i32)> = {
			let world = self.terrain.read();
			let Some(room) = world.room_at(position_of(self.square)) else {
				return false;
			};
			room.rects
				.iter()
				.flat_map(|rect| {
					(rect.x..rect.x + rect.width)
						.flat_map(move |x| (rect.y..rect.y + rect.height).map(move |y| (x, y)))
				})
				.collect()
		};
		squares.into_iter().filter(|&(x, y)| (x, y) != (self.square.x, self.square.y)).any(
			|(x, y)| {
				let position = SquarePos::new(x, y, self.square.z);
				self.sprites_on(position).iter().any(|sprite| tiles.contains(sprite))
			},
		)
	}

	// pzr:dev D490 the zombie loot density of a chunk is 0: the map's intensity is not read here, so `ZombiePopLootEffect` adds nothing to a chance
	fn zombie_density(&self) -> f32 {
		0.0
	}
}

/// The surroundings of a container that stands on no map square (a stand-in, a bag, a body): no room, no tiles, no zones.
pub struct NoPlace;

impl FillPlace for NoPlace {
	fn room(&self) -> Option<RoomRef<'_>> {
		None
	}

	fn square_holds_any_tile(
		&self,
		_: &[String],
	) -> bool {
		false
	}

	fn building_has_any_room(
		&self,
		_: &[String],
	) -> bool {
		false
	}

	fn in_any_zone(
		&self,
		_: &[String],
	) -> bool {
		false
	}

	fn room_holds_any_tile(
		&self,
		_: &[String],
	) -> bool {
		false
	}

	fn zombie_density(&self) -> f32 {
		0.0
	}
}
