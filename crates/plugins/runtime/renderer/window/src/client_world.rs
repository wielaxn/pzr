//! The world the window shows: the game's own world, which the simulation holds and the scene thread reads (one world per game), or, for a
//! window with no game (a scene viewer), the world built from the install by the render crates' world opener. The chunks the picture needs are
//! made as it asks for them, and the world is read through the shared world handle the renderer's snapshot holds.

use std::path::Path;

use pz_core::local_config::repo_root;
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::world::{
	ErosionSetup, SharedTerrain, SquareArea, WorldSeed, WorldView, open_world,
};

/// A world and the chunks made so far.
pub struct ClientWorld {
	world: SharedTerrain,
}

impl ClientWorld {
	/// Builds the world of an install for the golden seed: the world of a window that plays no game. No chunk is made yet.
	pub fn open(install: &Path) -> Result<ClientWorld, String> {
		let erosion = ErosionSetup::default_in(&repo_root());
		let map = open_world(install, &erosion, WorldSeed::default()).map_err(|e| e.to_string())?;
		for warning in map.problems().iter().filter(|p| p.starts_with("erosion is off")) {
			eprintln!("WARNING: {warning}");
		}
		Ok(ClientWorld::of_game(SharedTerrain::new(map)))
	}

	/// The world of a game: the simulation's own, read here and never copied.
	pub fn of_game(world: SharedTerrain) -> ClientWorld {
		ClientWorld {
			world,
		}
	}

	/// Makes the chunks of `area` (chunks already made are left alone).
	pub fn ensure_area(
		&mut self,
		area: SquareArea,
	) {
		self.world.ensure_area(area);
	}

	/// The world, for the renderer's snapshot.
	pub fn shared(&self) -> SharedWorld {
		self.world.reader()
	}
}
