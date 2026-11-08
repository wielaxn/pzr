//! Rooms and buildings of the world: the meta grid of the map folders with reverse indexes built once.
//!
//! The meta grid answers "which room is on this square" (map-files R4, R5). The reverse index adds "which building holds
//! this room", which the render world used to find by scanning every building for every square.

use std::collections::HashMap;
use std::slice;

use pz_data_maps::{Building, MetaGrid, Room};

use crate::view::{BuildingId, CellInfo, CellPos, CellRect, RoomId, SquarePos};

/// The rooms and buildings of a world.
#[derive(Debug, Clone)]
pub struct RoomIndex {
	grid: MetaGrid,
	room_slot: HashMap<i64, usize>,
	building_of_room: HashMap<i64, BuildingId>,
}

impl RoomIndex {
	/// Indexes a meta grid. A room listed by two buildings belongs to the first.
	pub fn new(grid: MetaGrid) -> RoomIndex {
		let mut room_slot = HashMap::with_capacity(grid.rooms.len());
		for (slot, room) in grid.rooms.iter().enumerate() {
			room_slot.entry(room.id).or_insert(slot);
		}
		let mut building_of_room = HashMap::new();
		for (index, building) in grid.buildings.iter().enumerate() {
			for &slot in &building.rooms {
				building_of_room.entry(grid.rooms[slot].id).or_insert(BuildingId(index as u32));
			}
		}
		RoomIndex {
			grid,
			room_slot,
			building_of_room,
		}
	}

	/// The meta grid the index was built over.
	pub fn grid(&self) -> &MetaGrid {
		&self.grid
	}

	pub fn room_at(
		&self,
		pos: SquarePos,
	) -> Option<&Room> {
		self.grid.room_at(pos.x, pos.y, pos.z)
	}

	pub fn outside_area_at(
		&self,
		pos: SquarePos,
	) -> Option<&Room> {
		self.grid.empty_outside_at(pos.x, pos.y, pos.z)
	}

	pub fn room(
		&self,
		id: RoomId,
	) -> Option<&Room> {
		self.room_slot.get(&id.0).map(|&slot| &self.grid.rooms[slot])
	}

	pub fn building_of_room(
		&self,
		id: RoomId,
	) -> Option<BuildingId> {
		self.building_of_room.get(&id.0).copied()
	}

	/// The building with this id. The id must come from this index.
	pub fn building(
		&self,
		id: BuildingId,
	) -> &Building {
		&self.grid.buildings[id.0 as usize]
	}

	pub fn listed_buildings(&self) -> ListedBuildings<'_> {
		ListedBuildings {
			listed: self.grid.building_list.iter(),
		}
	}

	/// The rooms of a building in record order (map-files R2); its outside areas are not included.
	pub fn rooms_of_building(
		&self,
		id: BuildingId,
	) -> BuildingRooms<'_> {
		BuildingRooms {
			rooms: &self.grid.rooms,
			slots: self.building(id).rooms.iter(),
		}
	}

	/// The outside areas of a building in record order (map-files R5), which `rooms_of_building` leaves out.
	pub fn outside_areas_of_building(
		&self,
		id: BuildingId,
	) -> BuildingRooms<'_> {
		BuildingRooms {
			rooms: &self.grid.rooms,
			slots: self.building(id).empty_outside.iter(),
		}
	}

	pub fn cell(
		&self,
		pos: CellPos,
	) -> Option<CellInfo> {
		self.grid.cells.get(&pos).map(|cell| CellInfo {
			room_count: cell.room_count,
			building_count: cell.buildings.len(),
		})
	}

	/// The cells the folders hold, as a rectangle (empty when there are none).
	pub fn map_bounds(&self) -> CellRect {
		let cells = || self.grid.cells.keys();
		let (Some(x_low), Some(y_low)) = (cells().map(|c| c.0).min(), cells().map(|c| c.1).min())
		else {
			return CellRect {
				low: (0, 0),
				high: (0, 0),
			};
		};
		let x_high = cells().map(|c| c.0).max().map_or(x_low, |x| x + 1);
		let y_high = cells().map(|c| c.1).max().map_or(y_low, |y| y + 1);
		CellRect {
			low: (x_low, y_low),
			high: (x_high, y_high),
		}
	}
}

/// The listed buildings in list order; a building may be listed more than once (map-files R6).
pub struct ListedBuildings<'a> {
	listed: slice::Iter<'a, usize>,
}

impl Iterator for ListedBuildings<'_> {
	type Item = BuildingId;

	fn next(&mut self) -> Option<BuildingId> {
		self.listed.next().map(|&index| BuildingId(index as u32))
	}
}

/// The rooms of one building.
pub struct BuildingRooms<'a> {
	rooms: &'a [Room],
	slots: slice::Iter<'a, usize>,
}

impl<'a> Iterator for BuildingRooms<'a> {
	type Item = &'a Room;

	fn next(&mut self) -> Option<&'a Room> {
		self.slots.next().map(|&slot| &self.rooms[slot])
	}
}
