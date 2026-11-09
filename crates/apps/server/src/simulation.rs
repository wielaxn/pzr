//! Which plugins the app has and in what order. The dedicated server and the client's in-process server both build theirs here.
//!
//! The order is the one the determinism app uses (`apps/sim-determinism`), with the settings first, the save plugin after the world it
//! saves, the net plugin after the world it reads, and the Lua plugin last so its delivery steps run last in their stages.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::sandbox_lookup::SandboxLookup;
use pz_actors::{ActorsPlugin, SimTunables};
use pz_audio::AudioPlugin;
use pz_climate::{ClimatePlugin, WorldClock};
use pz_core::local_config::repo_root;
use pz_entities::{App, Runner};
use pz_items::ItemsPlugin;
use pz_items::quirks::Quirks;
use pz_lua_api::LuaPlugin;
use pz_nav::NavPlugin;
use pz_net::{Millis, NetPlugin, ServerContent, ServerOptions};
use pz_options::{SandboxVariables, ServerSettings};
use pz_persistence::SavePlugin;
use pz_settings::{Registry, SettingsPlugin};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_time::{SimMode, TimePlugin};
use pz_vision::VisionPlugin;
use pz_world::{ErosionSetup, Terrain, WorldBuilder, WorldMap, WorldPlugin, WorldRecipe};
use pz_zombies::logic::population::PopulationOptions;
use pz_zombies::{Population, ZombieLore, ZombiesPlugin};

/// The seed of the world's random streams when the command line names none.
pub const DEFAULT_RANDOM_SEED: u64 = 0x5EED_0001;
/// The town the stored zombie intensity is read around: the shop front the navigation tests start from.
const INTENSITY_CENTRE: (i32, i32) = (10613, 9444);
/// How many chunks each way from the centre the stored zombie intensity is read for.
const INTENSITY_REACH_CHUNKS: i32 = 14;

/// What a simulation is made from.
#[derive(Debug, Clone)]
pub struct SimulationSetup {
	/// The game install the map, scripts and tile definitions are read from.
	pub install: PathBuf,
	/// Which loop the world stands for, which decides the tick rate.
	pub mode: SimMode,
	pub settings_file: Option<PathBuf>,
	/// `key=value` settings from the command line.
	pub settings: Vec<String>,
	/// The switches, numbers and key actions the settings may name: the host assembles them from every owner (the client does, for
	/// single-player). None: the dedicated server's own, which has none yet, so every switch, number and key in its file or pairs is refused.
	pub registry: Option<Registry>,
	/// A world save folder: read when chunks are made, written back by the save plugin.
	pub save: Option<PathBuf>,
	/// Save by timer as well as on request.
	pub save_every_seconds: Option<f64>,
	/// A flag that asks for a save when it is raised (SIGUSR1 sets one).
	pub save_flag: Option<Arc<AtomicBool>>,
	pub random_seed: u64,
	/// Boot the shipped Lua of the install and add the Lua plugin.
	pub lua: bool,
	pub lua_list: Option<PathBuf>,
	/// The stock's server options (`<server>.ini`) the game is set up with: the stock's defaults unless the host read a file. Held as
	/// a resource; the options no plugin reads yet are listed in `docs/design/engine-settings.md`.
	pub server_settings: ServerSettings,
	/// The stock's sandbox variables (`<server>_SandboxVars.lua`): the start date and day length reach the clock, the zombie options
	/// reach the population (`docs/design/engine-settings.md`, "Sandbox options read by the engine today").
	pub sandbox: SandboxVariables,
}

impl SimulationSetup {
	/// A dedicated server's world: the server tick, saved on request.
	pub fn server(install: PathBuf) -> SimulationSetup {
		SimulationSetup {
			install,
			mode: SimMode::Server,
			settings_file: None,
			settings: Vec::new(),
			registry: None,
			save: None,
			save_every_seconds: None,
			save_flag: None,
			random_seed: DEFAULT_RANDOM_SEED,
			lua: false,
			lua_list: None,
			server_settings: ServerSettings::defaults(),
			sandbox: SandboxVariables::defaults(),
		}
	}

	/// A single-player world: one process, stepped like a client.
	pub fn single_player(install: PathBuf) -> SimulationSetup {
		SimulationSetup {
			mode: SimMode::Solo,
			..SimulationSetup::server(install)
		}
	}
}

/// What the net plugin serves, for a server that has clients.
pub struct NetSetup {
	pub options: ServerOptions,
	pub content: Box<dyn ServerContent>,
	/// The host's clock reading when the world started.
	pub started: Millis,
}

/// The finished app and what was found wrong with the save while opening it.
pub struct Simulation {
	pub runner: Runner,
	pub problems: Vec<String>,
}

/// The settings of the run against the registry the host gave, or the empty one of a dedicated server.
fn settings_plugin(setup: &SimulationSetup) -> Result<SettingsPlugin, String> {
	let resolved = match &setup.registry {
		Some(registry) => {
			SettingsPlugin::resolve_with(registry, setup.settings_file.as_deref(), &setup.settings)
		}
		None => SettingsPlugin::resolve(setup.settings_file.as_deref(), &setup.settings),
	};
	resolved.map_err(|why| why.to_string())
}

/// Builds the app: settings, time, climate, items, actors, world, the save, nav, zombies with their population, vision, audio, then the
/// net and Lua plugins when asked for. The audio plugin has no device, so the server is silent.
///
/// `extra` adds the host's own plugins after the simulation's (the client adds its local player there).
pub fn build_simulation(
	setup: &SimulationSetup,
	net: Option<NetSetup>,
	extra: impl FnOnce(&mut App),
) -> Result<Simulation, String> {
	let mut problems = Vec::new();
	let world = build_world(setup)?;
	let sandbox = SandboxLookup::new(&setup.sandbox);
	let population = build_population(&world, setup, &sandbox);
	let mut app = App::new(&SimStage::ALL);
	app.resources.insert(WorldSeedNumber(setup.random_seed));
	app.resources.insert(population);
	app.resources.insert(setup.server_settings.clone());
	app.resources.insert(setup.sandbox.clone());
	app.resources.insert(WorldClock::for_new_world(&sandbox));
	app.add_plugin(settings_plugin(setup)?);
	app.add_plugin(TimePlugin::new(setup.mode));
	app.add_plugin(ClimatePlugin);
	app.add_plugin(ItemsPlugin::new(Quirks::default(), SimTunables::default().items));
	app.add_plugin(ActorsPlugin);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	if let Some(save) = save_plugin(setup, &mut problems)? {
		app.add_plugin(save);
	}
	app.add_plugin(NavPlugin);
	app.add_plugin(ZombiesPlugin);
	app.add_plugin(VisionPlugin);
	app.add_plugin(AudioPlugin);
	if let Some(net) = net {
		app.add_plugin(NetPlugin::new(net.options, net.content, net.started));
	}
	if setup.lua {
		app.add_plugin(LuaPlugin::new());
	}
	extra(&mut app);
	let runner = app.finish().map_err(|why| format!("the plugins make no plan: {why:?}"))?;
	Ok(Simulation {
		runner,
		problems,
	})
}

/// The zombie population the sandbox variables ask for: the `Zombies`, `Distribution` and `ZombieConfig.*` options, the `ZombieLore.*`
/// options a new zombie's stats are drawn from, and `ZombieVoronoiNoise`. With the stock variables it is the stock population.
fn build_population(
	world: &WorldMap,
	setup: &SimulationSetup,
	sandbox: &SandboxLookup<'_>,
) -> Population {
	Population::around_with(
		world,
		setup.random_seed,
		INTENSITY_CENTRE,
		INTENSITY_REACH_CHUNKS,
		PopulationOptions::from_lookup(sandbox),
		ZombieLore::from_lookup(sandbox),
		sandbox.voronoi_noise(),
	)
}

fn build_world(setup: &SimulationSetup) -> Result<WorldMap, String> {
	let erosion = ErosionSetup::default_in(&repo_root());
	let mut recipe = WorldRecipe::new(&setup.install, erosion);
	recipe.save = setup.save.clone();
	WorldBuilder::build(recipe).map_err(|why| why.message)
}

fn save_plugin(
	setup: &SimulationSetup,
	problems: &mut Vec<String>,
) -> Result<Option<SavePlugin>, String> {
	let Some(folder) = &setup.save else {
		return Ok(None);
	};
	let mut plugin = SavePlugin::open(folder, &setup.install, problems)
		.map_err(|why| format!("cannot open the save {}: {}", folder.display(), why.message))?;
	if let Some(flag) = &setup.save_flag {
		plugin = plugin.asked_by(flag.clone());
	}
	if let Some(seconds) = setup.save_every_seconds {
		let ticks = seconds * f64::from(setup.mode.tick_rate().per_second());
		plugin = plugin.every(ticks.max(1.0) as u32);
	}
	Ok(Some(plugin))
}
