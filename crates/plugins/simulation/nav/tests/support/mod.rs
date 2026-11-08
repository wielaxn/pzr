//! Shared by the path service tests: a small world, an app with the nav plugin, and a plugin that asks for the routes a test puts in a
//! resource (the part a plugin of characters plays in the game).

use pz_entities::{App, Runner};
use pz_nav::NavPlugin;
use pz_stages::SimStage;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_world::{Terrain, WorldPlugin};

#[path = "../../examples/shared/asking.rs"]
mod asking;
// Each test binary that includes this module uses its own part of it.
#[allow(unused_imports)]
pub use asking::{AskedRoutes, AskingPlugin};

fn floor_tiles() -> pz_world::TileCatalog {
	flat_catalog_with_types(&[
		("floor", None, &["solidfloor"], &[]),
		("crate", None, &["solid"], &[]),
	])
}

/// Ground of `size` by `size` squares with a crate on every square `crate_at` says yes to.
pub fn ground_with_crates(
	size: i32,
	crate_at: impl Fn(i32, i32) -> bool,
) -> FlatWorld {
	let mut flat = FlatWorld::new(floor_tiles());
	for y in 0..size {
		for x in 0..size {
			let mut objects = vec![FlatObject::plain("floor")];
			if crate_at(x, y) {
				objects.push(FlatObject::plain("crate"));
			}
			flat = flat.with_square((x, y, 0), &objects);
		}
	}
	flat
}

/// An app with the world plugin over `world`, the nav plugin and the asking plugin.
pub fn nav_app(world: FlatWorld) -> Runner {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	app.add_plugin(NavPlugin);
	app.add_plugin(AskingPlugin);
	app.finish().expect("the nav plugin plans")
}
