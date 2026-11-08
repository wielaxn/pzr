//! The world as the renderer reads it.

use std::sync::{Arc, RwLock};

use pz_world::WorldView;

/// A world that can be read from the scene thread while its owner keeps it.
pub type SharedWorld = Arc<RwLock<dyn WorldView + Send + Sync>>;

/// What the renderer reads of the simulation. The host (the client's scene thread, the harness) fills it before it asks for a picture.
///
/// Today this is the whole world behind a lock, read in full by the Extract and Plan systems; `WorldView::revision` and the per-chunk
/// revisions the square cache already keeps are the change cursor (ecs.md section 35). The double-buffered copy built at the end of
/// a simulation tick (ecs.md 9.5) replaces it when the client talks to an in-process server.
#[derive(Default)]
pub struct Snapshot {
	world: Option<SharedWorld>,
}

impl Snapshot {
	/// Reads `world`, which the caller may keep and change between pictures.
	pub fn of(world: SharedWorld) -> Snapshot {
		Snapshot {
			world: Some(world),
		}
	}

	/// Reads `world`, which nobody else holds.
	pub fn owning(world: impl WorldView + Send + Sync + 'static) -> Snapshot {
		Snapshot::of(Arc::new(RwLock::new(world)))
	}

	/// The world to read.
	pub fn handle(&self) -> &SharedWorld {
		self.world.as_ref().expect("the host fills the snapshot before it asks for a picture")
	}
}
