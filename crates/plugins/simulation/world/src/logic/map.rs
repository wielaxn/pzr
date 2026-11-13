//! The world: tile catalog, rooms and buildings, the chunks made so far, and the source that makes more.

use crate::types::Entities;
use pz_core::WorldSeed;
use pz_data_maps::{Building, MetaGrid, Room};

use crate::build::{ChunkSource, PlacedBasements, SaveOverlay};
use crate::edit::{AppliedEdits, ChangeLog, EditTrail, EditableWorld, WorldCommands, WorldEditor};
use crate::rooms::{BuildingRooms, ListedBuildings, RoomIndex};
use crate::terrain::ChunkStore;
use crate::tiles::TileCatalog;
use crate::view::{
	BuildingId, CellInfo, CellPos, CellRect, ChunkIter, ChunkPos, ChunkRef, ErosionStatus,
	LoadReport, ReleaseReport, RoomId, SquareArea, SquarePos, WorldLoad, WorldRevision, WorldSetup,
	WorldView,
};

/// A world built for a seed, with the chunks made so far. Made by [`WorldBuilder`](crate::WorldBuilder).
pub struct WorldMap {
	seed: WorldSeed,
	setup: WorldSetup,
	tiles: TileCatalog,
	rooms: RoomIndex,
	chunks: ChunkStore,
	source: ChunkSource,
	erosion: ErosionStatus,
	problems: Vec<String>,
	trail: EditTrail,
	max_loaded_chunks: Option<usize>,
}

impl WorldMap {
	pub(crate) fn assemble(
		seed: WorldSeed,
		setup: WorldSetup,
		tiles: TileCatalog,
		rooms: RoomIndex,
		source: ChunkSource,
		problems: Vec<String>,
		max_loaded_chunks: Option<usize>,
	) -> WorldMap {
		let erosion = source.erosion().status(&setup.erosion);
		WorldMap {
			seed,
			setup,
			tiles,
			rooms,
			chunks: ChunkStore::new(),
			source,
			erosion,
			problems,
			trail: EditTrail::default(),
			max_loaded_chunks,
		}
	}

	/// What the pictures of this world leave out because of erosion, for the render sidecar's `unsupported` list.
	pub fn erosion_unsupported(&self) -> Vec<String> {
		self.source.erosion().unsupported()
	}

	/// The rooms and buildings of the map folders, with the intensity of every chunk.
	pub fn meta_grid(&self) -> &MetaGrid {
		self.rooms.grid()
	}

	/// The basements and access stamps this world placed, and the buildings they made.
	pub fn basements(&self) -> &PlacedBasements {
		self.source.basements()
	}

	/// The save this world reads chunks from, when it was built over one.
	pub fn save(&self) -> Option<&SaveOverlay> {
		self.source.save()
	}

	/// The outside areas of a building in record order (the view's `rooms_of_building` lists its rooms only).
	pub fn outside_areas_of_building(
		&self,
		id: BuildingId,
	) -> BuildingRooms<'_> {
		self.rooms.outside_areas_of_building(id)
	}

	/// An editor that changes this world at once. `entities` is where promoted objects live.
	pub fn editor<'a>(
		&'a mut self,
		entities: &'a mut Entities,
	) -> WorldEditor<'a> {
		WorldEditor::new(&mut self.chunks, &self.tiles, &mut self.trail, entities)
	}

	/// Says the chunk was saved: it is no longer dirty. False when it is not loaded.
	pub fn mark_chunk_saved(
		&mut self,
		pos: ChunkPos,
	) -> bool {
		let Some(chunk) = self.chunks.get_mut(pos) else {
			return false;
		};
		chunk.dirty = false;
		true
	}

	/// Makes the chunk at `pos` unless it is loaded; true when it was made.
	fn ensure_chunk(
		&mut self,
		pos: ChunkPos,
	) -> bool {
		if self.chunks.contains(pos) {
			return false;
		}
		let made = self.source.chunk(self.rooms.grid(), &mut self.tiles, pos);
		self.problems.extend(made.problems);
		self.chunks.insert(made.chunk);
		true
	}
}

impl WorldView for WorldMap {
	fn seed(&self) -> &WorldSeed {
		&self.seed
	}

	fn setup(&self) -> &WorldSetup {
		&self.setup
	}

	fn revision(&self) -> WorldRevision {
		self.trail.revision()
	}

	fn tiles(&self) -> &TileCatalog {
		&self.tiles
	}

	fn chunk(
		&self,
		pos: ChunkPos,
	) -> Option<ChunkRef<'_>> {
		self.chunks.get(pos).map(ChunkRef::new)
	}

	fn is_loaded(
		&self,
		pos: ChunkPos,
	) -> bool {
		self.chunks.contains(pos)
	}

	fn loaded_chunks(&self) -> ChunkIter<'_> {
		ChunkIter {
			chunks: self.chunks.iter(),
		}
	}

	fn room_at(
		&self,
		pos: SquarePos,
	) -> Option<&Room> {
		self.rooms.room_at(pos)
	}

	fn outside_area_at(
		&self,
		pos: SquarePos,
	) -> Option<&Room> {
		self.rooms.outside_area_at(pos)
	}

	fn room(
		&self,
		id: RoomId,
	) -> Option<&Room> {
		self.rooms.room(id)
	}

	fn is_roof_fixed(
		&self,
		id: RoomId,
	) -> bool {
		self.trail.roof_is_fixed(id)
	}

	fn building_of_room(
		&self,
		id: RoomId,
	) -> Option<BuildingId> {
		self.rooms.building_of_room(id)
	}

	fn building(
		&self,
		id: BuildingId,
	) -> &Building {
		self.rooms.building(id)
	}

	fn rooms_of_building(
		&self,
		id: BuildingId,
	) -> BuildingRooms<'_> {
		self.rooms.rooms_of_building(id)
	}

	fn listed_buildings(&self) -> ListedBuildings<'_> {
		self.rooms.listed_buildings()
	}

	fn cell(
		&self,
		pos: CellPos,
	) -> Option<CellInfo> {
		self.rooms.cell(pos)
	}

	fn map_bounds(&self) -> CellRect {
		self.rooms.map_bounds()
	}

	fn erosion(&self) -> &ErosionStatus {
		&self.erosion
	}

	fn problems(&self) -> &[String] {
		&self.problems
	}
}

impl WorldLoad for WorldMap {
	fn ensure_area(
		&mut self,
		area: SquareArea,
	) -> LoadReport {
		let made = area.chunks().filter(|&pos| self.ensure_chunk(pos)).collect();
		LoadReport {
			made,
		}
	}

	fn has_chunk_limit(&self) -> bool {
		self.max_loaded_chunks.is_some()
	}

	fn release_unreferenced(
		&mut self,
		keep: &[SquareArea],
	) -> ReleaseReport {
		let Some(budget) = self.max_loaded_chunks else {
			return ReleaseReport::default();
		};
		let unreferenced: Vec<ChunkPos> = self
			.chunks
			.iter()
			.filter(|chunk| chunk.can_be_released())
			.map(|chunk| chunk.pos)
			.filter(|&pos| !keep.iter().any(|area| area.touches_chunk(pos)))
			.collect();
		let excess = self.chunks.len().saturating_sub(budget);
		let released: Vec<ChunkPos> = unreferenced.into_iter().take(excess).collect();
		for &pos in &released {
			self.chunks.remove(pos);
		}
		ReleaseReport {
			released,
		}
	}
}

impl EditableWorld for WorldMap {
	fn apply(
		&mut self,
		commands: &mut WorldCommands,
		entities: &mut Entities,
	) -> AppliedEdits {
		self.editor(entities).apply_all(commands)
	}

	fn take_changes(&mut self) -> ChangeLog {
		self.trail.take_log()
	}

	fn mark_chunk_saved(
		&mut self,
		pos: ChunkPos,
	) -> bool {
		WorldMap::mark_chunk_saved(self, pos)
	}
}
