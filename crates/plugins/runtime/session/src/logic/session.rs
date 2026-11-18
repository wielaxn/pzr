//! The assembly of a session: the app of the plugins every game has, over a world the build made.

use pz_actors::{ActorsPlugin, SimTunables};
use pz_audio::AudioPlugin;
use pz_climate::ClimatePlugin;
use pz_entities::{App, Runner, Stepping};
use pz_items::ItemsPlugin;
use pz_items::quirks::Quirks;
use pz_lua_api::{LuaTickEventsPlugin, StartPlace, StartedWorld};
use pz_settings::SettingsPlugin;
use pz_stages::{SimStage, WorldSeedNumber};
use pz_time::TimePlugin;
use pz_vision::VisionPlugin;
use pz_world::{ChunkWindow, Terrain, WorldPlugin};
use pz_nav::NavPlugin;
use pz_zombies::{PopulationPlugin, ZombieFightPlugin, ZombiesPlugin};

use crate::ecs::plugin::SessionPlugin;
use crate::logic::start_population::start_population;
use crate::types::session_setup::SessionSetup;
use crate::types::session_zombies::SessionZombies;

/// Whole ticks one frame may run to catch up; the rest of a long stall is dropped.
const MAX_CATCH_UP: u32 = 5;

/// A world being played: the app with the world's terrain, clock, characters, items and vision, stepped at the role's fixed rate, the place a new
/// character starts at and the chunk window it was built with (the width the host gives the players it adds: [`ChunkWindowWidth`](crate::ChunkWindowWidth)).
///
/// Dropping the session tears the world down.
pub struct Session {
	pub runner: Runner,
	/// The square a new character is placed on.
	pub start_place: StartPlace,
	/// The window of chunks the build made around the start.
	pub window: ChunkWindow,
}

impl Session {
	/// Takes `world` into a new app: its map is the terrain, its clock the game clock. The zombie population is made from the sandbox options of `setup`
	/// and the place the build registered as zombie-free; it makes the zombies of the chunks round the player and nothing else of the zombies runs (no
	/// behaviour, no path finder: the nav plugin has no system that asks for a route but the zombies').
	///
	/// `extra` adds the host's own plugins (the played character's, a position log, a net socket) after the session's and before the Lua tick events, so
	/// `OnTick` is the last system of the update.
	pub fn start(
		setup: &SessionSetup,
		world: StartedWorld,
		extra: impl FnOnce(&mut App),
	) -> Result<Session, String> {
		let StartedWorld {
			map,
			place,
			window,
			clock,
			zombie_free,
			..
		} = world;
		let mode = setup.role.mode();
		let ticks_per_second = mode.tick_rate().per_second();
		let mut app = App::new(&SimStage::ALL);
		if setup.zombies == SessionZombies::Population {
			app.resources.insert(start_population(
				&map,
				&setup.sandbox,
				(&place, window),
				(zombie_free, ticks_per_second),
			));
		}
		app.resources.insert(WorldSeedNumber(setup.random_seed));
		app.resources.insert(setup.server_settings.clone());
		app.resources.insert(setup.sandbox.clone());
		app.resources.insert(clock);
		if let Some(climate) = &setup.climate {
			app.resources.insert(climate.clone());
		}
		app.add_plugin(settings_plugin(setup)?);
		app.add_plugin(TimePlugin::new(mode));
		app.add_plugin(ClimatePlugin);
		app.add_plugin(ItemsPlugin::new(Quirks::default(), SimTunables::default().items));
		app.add_plugin(ActorsPlugin);
		app.add_plugin(WorldPlugin::with_terrain(Terrain::new(map)));
		app.add_plugin(SessionPlugin);
		// pzr:dev D273 the zombies do not think or move, and no path finder runs for them: the population plugin makes them and the zombies plugin is not added
		add_zombies(&mut app, setup.zombies);
		app.add_plugin(VisionPlugin);
		app.add_plugin(AudioPlugin);
		extra(&mut app);
		app.add_plugin(LuaTickEventsPlugin);
		let mut runner =
			app.finish().map_err(|why| format!("the plugins make no plan: {why:?}"))?;
		runner.set_stepping(Stepping::Fixed {
			tick_rate: f64::from(mode.tick_rate().per_second()),
			max_catch_up: MAX_CATCH_UP,
		});
		Ok(Session {
			runner,
			start_place: place,
			window,
		})
	}
}

/// The zombie plugins of the session: the population alone, or (for the placed targets of a debug session) the zombie rules with the fight and no population.
fn add_zombies(
	app: &mut App,
	zombies: SessionZombies,
) {
	match zombies {
		SessionZombies::Population => {
			app.add_plugin(PopulationPlugin);
		}
		SessionZombies::PlacedTargets => {
			app.add_plugin(NavPlugin);
			app.add_plugin(ZombiesPlugin);
			app.add_plugin(ZombieFightPlugin);
		}
	}
}

/// The settings of the run against the registry the host gave, or the empty one of a dedicated server.
fn settings_plugin(setup: &SessionSetup) -> Result<SettingsPlugin, String> {
	let resolved = match &setup.registry {
		Some(registry) => {
			SettingsPlugin::resolve_with(registry, setup.settings_file.as_deref(), &setup.settings)
		}
		None => SettingsPlugin::resolve(setup.settings_file.as_deref(), &setup.settings),
	};
	resolved.map_err(|why| why.to_string())
}
