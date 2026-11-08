//! The squares, chunks and objects of the world as one resource.

use pz_entities::hecs::World as Entities;

use crate::logic::edit::{AppliedEdits, ChangeLog, EditableWorld, WorldCommands};
use crate::logic::view::{ChunkPos, LoadReport, ReleaseReport, SquareArea, WorldLoad, WorldView};

/// A world that can be read, given chunks and edited: the map built for a seed, or the hand-built test world.
pub trait TerrainWorld: EditableWorld + WorldLoad + Send {}

impl<T: EditableWorld + WorldLoad + Send> TerrainWorld for T {}

/// The terrain every plugin that reads squares takes as a resource. Systems read it through [`Terrain::view`]; only the systems of the
/// World stage (and a host that holds the world exclusively) change it.
pub struct Terrain(Box<dyn TerrainWorld>);

impl Terrain {
	/// Holds `world` as the terrain.
	pub fn new(world: impl TerrainWorld + 'static) -> Terrain {
		Terrain(Box::new(world))
	}

	/// The squares, for a read. The view can be shared between threads.
	pub fn view(&self) -> &(dyn WorldView + Sync) {
		self.0.as_ref()
	}

	/// Makes the chunks that cover `area` and are not loaded yet.
	pub fn ensure_area(
		&mut self,
		area: SquareArea,
	) -> LoadReport {
		self.0.ensure_area(area)
	}

	/// Lets go of loaded chunks that no area of `keep` touches, when the world has a limit on how many it keeps.
	pub fn release_unreferenced(
		&mut self,
		keep: &[SquareArea],
	) -> ReleaseReport {
		self.0.release_unreferenced(keep)
	}

	/// Applies the recorded edits in order and empties the list. Promotion and removal reach into `entities`.
	pub fn apply(
		&mut self,
		commands: &mut WorldCommands,
		entities: &mut Entities,
	) -> AppliedEdits {
		self.0.apply(commands, entities)
	}

	/// Hands over the log of changes since the last call.
	pub fn take_changes(&mut self) -> ChangeLog {
		self.0.take_changes()
	}

	/// Says the chunk's file was written: it is no longer dirty. False when the chunk is not loaded.
	pub fn mark_chunk_saved(
		&mut self,
		pos: ChunkPos,
	) -> bool {
		self.0.mark_chunk_saved(pos)
	}
}
