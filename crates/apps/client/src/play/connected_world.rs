//! The world a connected client simulates round its own player: the map of the install (the squares, walls and furniture the player is
//! stopped by), the items and actors the player's character is made of, and the player's plugins. Nothing else of the server's world
//! runs here yet: the zombies, the other players and the items on the ground are the server's, and are not shown.

use pz_actors::{ActorsPlugin, SimTunables};
use pz_climate::ClimatePlugin;
use pz_core::local_config::repo_root;
use pz_entities::{App, Runner};
use pz_items::ItemsPlugin;
use pz_items::quirks::Quirks;
use pz_stages::SimStage;
use pz_time::{SimMode, TimePlugin};
use pz_world::{ErosionSetup, Terrain, WorldBuilder, WorldPlugin, WorldRecipe};

use crate::args::ClientRun;
use crate::play::animation_data::load_player_animation;
use crate::play::player_plugins::add_player_plugins;

/// The loop a client's world stands for: the one of a single-player game, stepped by the frames of the window.
const CLIENT_MODE: SimMode = SimMode::Solo;

/// The app of a connected client: the world of the install and the local player's plugins.
pub fn build_connected_runner(run: &ClientRun) -> Result<Runner, String> {
	let install = &run.window.install;
	// pzr:dev D093 the connected player collides with the install's map as the client makes it, not with the squares the server sent (a door the server opened or a wall another player built does not count)
	let map =
		WorldBuilder::build(WorldRecipe::new(install, ErosionSetup::default_in(&repo_root())))
			.map_err(|why| why.message)?;
	let animation = if run.animation {
		load_player_animation(install)
	} else {
		None
	};
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(TimePlugin::new(CLIENT_MODE));
	app.add_plugin(ClimatePlugin);
	app.add_plugin(ItemsPlugin::new(Quirks::default(), SimTunables::default().items));
	app.add_plugin(ActorsPlugin);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(map)));
	add_player_plugins(&mut app, run, animation);
	app.finish().map_err(|why| format!("the plugins make no plan: {why:?}"))
}

/// The updates a second of a client's simulation: the one a single-player game runs at.
pub fn client_tick_rate() -> f64 {
	f64::from(CLIENT_MODE.tick_rate().per_second())
}
