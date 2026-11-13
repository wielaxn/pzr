//! The two ways the rest of the engine uses the world: [`WorldView`] reads it, [`WorldLoad`] makes chunks.
//!
//! Reading never loads: a chunk that is not made reads as absent. A render harness or the server loads the area first
//! and then reads (`docs/design/world.md` section 2.3).

use pz_core::WorldSeed;
use pz_data_maps::{Building, Room};

use super::area::{
	BuildingId, CellPos, CellRect, ChunkPos, RoomId, SquareArea, SquarePos, WorldRevision,
};
use super::refs::{ChunkIter, ChunkRef, ObjectRef, SquareRef};
use super::state::{CellInfo, ErosionStatus, LoadReport, ObjectState, ReleaseReport, WorldSetup};
use crate::rooms::{BuildingRooms, ListedBuildings};
use crate::tiles::TileCatalog;

/// Read-only access to a world. Every method returns a concrete type, so `&dyn WorldView` works.
pub trait WorldView {
	// Identity
	fn seed(&self) -> &WorldSeed;
	fn setup(&self) -> &WorldSetup;
	/// Rises on every edit of the world anywhere.
	fn revision(&self) -> WorldRevision;
	fn tiles(&self) -> &TileCatalog;

	// Squares and chunks. `None` means "not loaded" for `chunk`, "not loaded or no such square" for `square`.
	fn chunk(
		&self,
		pos: ChunkPos,
	) -> Option<ChunkRef<'_>>;
	fn is_loaded(
		&self,
		pos: ChunkPos,
	) -> bool;
	/// The loaded chunks in ascending chunk y, then chunk x.
	fn loaded_chunks(&self) -> ChunkIter<'_>;

	/// The square at a position: its chunk, then the square in it.
	fn square(
		&self,
		pos: SquarePos,
	) -> Option<SquareRef<'_>> {
		self.chunk(pos.chunk())?.square(pos.local(), pos.z)
	}

	// Rooms and buildings
	/// The room of a square: the last room added to the chunk wins (map-files R4).
	fn room_at(
		&self,
		pos: SquarePos,
	) -> Option<&Room>;
	/// The outside area of a square (map-files R5).
	fn outside_area_at(
		&self,
		pos: SquarePos,
	) -> Option<&Room>;
	fn room(
		&self,
		id: RoomId,
	) -> Option<&Room>;
	/// Whether the room has had its roof floors added by a player standing over it (cutaway.md C31 a).
	fn is_roof_fixed(
		&self,
		id: RoomId,
	) -> bool;
	fn building_of_room(
		&self,
		id: RoomId,
	) -> Option<BuildingId>;
	/// The building of the room at a position, on any level.
	fn building_at(
		&self,
		pos: SquarePos,
	) -> Option<BuildingId> {
		self.building_of_room(RoomId(self.room_at(pos)?.id))
	}
	fn building(
		&self,
		id: BuildingId,
	) -> &Building;
	/// The rooms of a building, in record order.
	fn rooms_of_building(
		&self,
		id: BuildingId,
	) -> BuildingRooms<'_>;
	/// The listed buildings in list order (map-files R6).
	fn listed_buildings(&self) -> ListedBuildings<'_>;

	// Cells
	fn cell(
		&self,
		pos: CellPos,
	) -> Option<CellInfo>;
	fn map_bounds(&self) -> CellRect;

	/// The state of an object: the state its chunk keeps once the object has been promoted and changed, else the state of an untouched
	/// object of its kind and picture (`ObjectState::initial_of`).
	fn object_state(
		&self,
		object: ObjectRef<'_>,
	) -> ObjectState {
		object.state(self.tiles())
	}

	// Erosion and diagnostics
	fn erosion(&self) -> &ErosionStatus;
	/// Problems met while loading and making chunks (the game logs them and carries on; so do we).
	fn problems(&self) -> &[String];
}

/// Makes and drops chunks.
pub trait WorldLoad {
	/// Makes every chunk that touches `area` and is not loaded, in ascending (chunk y, chunk x) order.
	fn ensure_area(
		&mut self,
		area: SquareArea,
	) -> LoadReport;
	/// Whether the world holds a limit on loaded chunks: one with no limit never releases any, and asking it to is a read.
	fn has_chunk_limit(&self) -> bool {
		true
	}
	/// Drops loaded chunks outside every area of `keep` when the world holds more chunks than its budget allows.
	fn release_unreferenced(
		&mut self,
		keep: &[SquareArea],
	) -> ReleaseReport;
}
