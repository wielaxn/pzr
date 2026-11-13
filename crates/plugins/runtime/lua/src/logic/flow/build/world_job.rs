//! The two jobs of the build that need no Lua and run on threads of their own: reading the tile definitions, and building the world of the maps.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_core::local_config::repo_root;
use pz_data_tiles::SpriteTable;
use pz_world::{
	ErosionSetup, StartDate, WorldBuildError, WorldBuilder, WorldMap, WorldRecipe, WorldSeed,
	read_tile_table,
};

use super::worker::Worker;

/// The tile definitions being read.
pub type TileJob = Worker<Result<Arc<SpriteTable>, WorldBuildError>>;
/// The world being built.
pub type WorldJob = Worker<Result<WorldMap, WorldBuildError>>;

/// What the world of a new game is made from.
pub struct WorldInputs {
	pub install: PathBuf,
	/// The map folders, joined with `;`; empty keeps the builder's default map.
	pub map_setting: String,
	/// The seed text of the world generator; empty gives the default seed.
	pub seed: String,
	/// The date the game starts on, for erosion.
	pub start: StartDate,
}

/// Starts reading the tile definitions of the install.
pub fn start_tile_job(install: &Path) -> TileJob {
	let install = install.to_path_buf();
	Worker::spawn("tile-definitions", move || read_tile_table(&install).map(Arc::new))
}

/// Starts building the world: the map folders, the meta grid, the basements for the seed, erosion at the start date. The tile table the first job read
/// is given to the world as its own copy; without one the build reads the tile definitions itself.
pub fn start_world_job(
	inputs: WorldInputs,
	tiles: Option<Arc<SpriteTable>>,
) -> WorldJob {
	Worker::spawn("world-build", move || {
		let mut erosion = ErosionSetup::default_in(&repo_root());
		erosion.start = inputs.start;
		let mut recipe = WorldRecipe::new(inputs.install, erosion);
		if !inputs.map_setting.is_empty() {
			recipe.map_setting = inputs.map_setting;
		}
		if !inputs.seed.is_empty() {
			recipe.seed = WorldSeed::new(&inputs.seed);
		}
		recipe.tiles = tiles.map(|table| (*table).clone());
		WorldBuilder::build(recipe)
	})
}
