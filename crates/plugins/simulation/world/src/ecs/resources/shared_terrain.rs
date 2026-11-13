//! The one world of a game, held once and read from every thread that needs it.

use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::ecs::resources::terrain::TerrainWorld;
use crate::logic::view::{LoadReport, ReleaseReport, SquareArea, WorldView};

/// A world that more than one thread holds: the simulation's terrain and the renderer's scene thread read the same squares, so a change the
/// simulation makes is in the next picture and no second copy of the map exists. Cloning the handle shares the world; it never copies it.
///
/// Readers share the lock; the simulation takes it exclusively only for the edits of its World stage, and a thread that makes chunks takes it
/// only when a chunk is missing.
#[derive(Clone)]
pub struct SharedTerrain {
	world: Arc<RwLock<dyn TerrainWorld>>,
	reading: Arc<RwLock<dyn WorldView + Send + Sync>>,
}

impl SharedTerrain {
	/// Takes `world` as the one world of a game.
	pub fn new(world: impl TerrainWorld + 'static) -> SharedTerrain {
		let lock = Arc::new(RwLock::new(world));
		SharedTerrain {
			world: lock.clone(),
			reading: lock,
		}
	}

	/// The world for a read: the squares, chunks and objects as they stand.
	pub fn read(&self) -> RwLockReadGuard<'_, dyn TerrainWorld + 'static> {
		self.world.read().unwrap_or_else(PoisonError::into_inner)
	}

	/// The world for a change, held by no other reader or writer while the guard lives.
	pub fn write(&self) -> RwLockWriteGuard<'_, dyn TerrainWorld + 'static> {
		self.world.write().unwrap_or_else(PoisonError::into_inner)
	}

	/// The world as the renderer reads it (the handle its snapshot holds): the same lock as [`SharedTerrain::read`].
	pub fn reader(&self) -> Arc<RwLock<dyn WorldView + Send + Sync>> {
		self.reading.clone()
	}

	/// Makes the chunks that cover `area` and are not loaded yet. A world that has them all is only read, so a thread that draws the world is
	/// never held up by one that asks every update for chunks it has.
	// pzr:opt D292 asking for chunks the world already has, or for a release in a world with no chunk limit, takes only a read hold of the shared world (shared_terrain test)
	pub fn ensure_area(
		&self,
		area: SquareArea,
	) -> LoadReport {
		let missing = {
			let world = self.read();
			area.chunks().any(|chunk| !world.is_loaded(chunk))
		};
		if missing {
			self.write().ensure_area(area)
		} else {
			LoadReport::default()
		}
	}

	/// Lets go of loaded chunks that no area of `keep` touches, when the world has a limit on how many it keeps; a world with no limit is only read.
	pub fn release_unreferenced(
		&self,
		keep: &[SquareArea],
	) -> ReleaseReport {
		if self.read().has_chunk_limit() {
			self.write().release_unreferenced(keep)
		} else {
			ReleaseReport::default()
		}
	}
}
