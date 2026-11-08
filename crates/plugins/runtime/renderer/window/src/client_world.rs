//! The world the window shows: built from the install by the render crates' world opener, loaded around what the picture needs,
//! and read through the shared world handle the renderer's snapshot holds.
//!
//! This is the stand-in until the in-process server supplies the world; the player is not drawn.

use std::path::Path;
use std::sync::{Arc, RwLock};

use pz_core::local_config::repo_root;
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::world::{
	ErosionSetup, SquareArea, WorldLoad, WorldMap, WorldSeed, WorldView, open_world,
};

/// A world and the chunks made so far.
pub struct ClientWorld {
	map: Arc<RwLock<WorldMap>>,
}

impl ClientWorld {
	/// Builds the world of an install for the golden seed. No chunk is made yet.
	pub fn open(install: &Path) -> Result<ClientWorld, String> {
		let erosion = ErosionSetup::default_in(&repo_root());
		let map = open_world(install, &erosion, WorldSeed::default()).map_err(|e| e.to_string())?;
		for warning in map.problems().iter().filter(|p| p.starts_with("erosion is off")) {
			eprintln!("WARNING: {warning}");
		}
		Ok(ClientWorld {
			map: Arc::new(RwLock::new(map)),
		})
	}

	/// Makes the chunks of `area` (chunks already made are left alone).
	pub fn ensure_area(
		&mut self,
		area: SquareArea,
	) {
		self.map.write().expect("the scene thread is the only writer").ensure_area(area);
	}

	/// The world, for the renderer's snapshot.
	pub fn shared(&self) -> SharedWorld {
		self.map.clone()
	}
}
