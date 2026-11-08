//! One path finder together with the squares it has read: everything one thread needs to answer route requests over a world.
//!
//! A search reads the world and writes only the finder's own buffers and the cache of squares, so a searcher answers a request the same
//! way whichever searcher it is and whatever it has answered before. The service keeps one per worker of a parallel batch.

use pz_world::WorldView;

use crate::logic::finder::PathFinder;
use crate::logic::request::{PathAnswer, PathRequest};
use crate::logic::world_view::{NavCache, WorldNavView};

/// A finder and the cache of the squares it has read.
#[derive(Default)]
pub struct Searcher {
	// pzr:opt D001 each worker keeps its own finder and square cache so that searches can run side by side (path_batches)
	finder: PathFinder,
	cache: NavCache,
}

impl Searcher {
	/// A searcher that has read nothing yet.
	pub fn new() -> Searcher {
		Searcher::default()
	}

	/// Answers one request over `world` as it is now.
	pub fn search(
		&mut self,
		world: &dyn WorldView,
		request: &PathRequest,
	) -> PathAnswer {
		self.finder.find(&self.cache.view(world), request)
	}

	/// A view of `world` that reads and fills this searcher's cache.
	pub fn view<'w>(
		&'w mut self,
		world: &'w dyn WorldView,
	) -> WorldNavView<'w> {
		self.cache.view(world)
	}

	/// Forgets the squares read (a different world is going to be read).
	pub fn forget_world(&mut self) {
		self.cache.clear();
	}
}
