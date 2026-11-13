//! The squares, chunks and objects of the world as one resource.

use std::ops::Deref;
use std::sync::RwLockReadGuard;

use pz_entities::hecs::World as Entities;

use crate::ecs::resources::shared_terrain::SharedTerrain;
use crate::logic::edit::{AppliedEdits, ChangeLog, EditableWorld, WorldCommands};
use crate::logic::view::{ChunkPos, LoadReport, ReleaseReport, SquareArea, WorldLoad, WorldView};

/// A world that can be read, given chunks and edited: the map built for a seed, or the hand-built test world.
pub trait TerrainWorld: EditableWorld + WorldLoad + Send {}

impl<T: EditableWorld + WorldLoad + Send> TerrainWorld for T {}

/// The terrain every plugin that reads squares takes as a resource. Systems read it through [`Terrain::view`]; only the systems of the
/// World stage (and a host that holds the world exclusively) change it.
///
/// The world behind it is a [`SharedTerrain`]: the renderer's scene thread reads the same world, so the one map of a game is held once.
pub struct Terrain(SharedTerrain);

/// A read of the terrain: the world as a [`WorldView`] that can be shared between threads, valid while the value lives. Nothing changes the
/// world meanwhile, and the terrain cannot be changed through the same resource until the value is dropped.
pub struct TerrainView<'a>(RwLockReadGuard<'a, dyn TerrainWorld + 'static>);

impl Deref for TerrainView<'_> {
	type Target = dyn WorldView + Sync;

	fn deref(&self) -> &Self::Target {
		&*self.0
	}
}

impl Terrain {
	/// Holds `world` as the terrain, in a world of its own.
	pub fn new(world: impl TerrainWorld + 'static) -> Terrain {
		Terrain(SharedTerrain::new(world))
	}

	/// Holds a world another thread reads as well.
	pub fn sharing(shared: SharedTerrain) -> Terrain {
		Terrain(shared)
	}

	/// The handle that lets another thread read this world (the renderer's scene thread).
	pub fn shared(&self) -> SharedTerrain {
		self.0.clone()
	}

	/// The squares, for a read. The view can be shared between threads.
	pub fn view(&self) -> TerrainView<'_> {
		TerrainView(self.0.read())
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
		self.0.write().apply(commands, entities)
	}

	/// Hands over the log of changes since the last call.
	pub fn take_changes(&mut self) -> ChangeLog {
		self.0.write().take_changes()
	}

	/// Says the chunk's file was written: it is no longer dirty. False when the chunk is not loaded.
	pub fn mark_chunk_saved(
		&mut self,
		pos: ChunkPos,
	) -> bool {
		self.0.write().mark_chunk_saved(pos)
	}
}
