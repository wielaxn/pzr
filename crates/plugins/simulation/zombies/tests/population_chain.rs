//! The population through the scheduler gives the zombies of the rules called directly, on the real map.
//!
//! The `zombie_population` harness replays its runs by calling the population rules on a bare `hecs` world, with the loaded chunks and
//! the world age given by the script. That leaves the four World-stage systems (the loaded chunks, the zombies outside them, the rules
//! and the zombies made and removed at the stage boundary) out of the harness. This test runs the same sequence of loaded sets and
//! ages once the harness's way and once through the plugin's systems, and compares the zombies. Skipped when the install is missing.

use std::collections::BTreeSet;

use pz_actors::placement::Position;
use pz_core::seed::GOLDEN_SEED_TEXT;
use pz_entities::hecs::{With, World};
use pz_entities::{App, Out, Plugin, PluginCtx, PluginKey, Res, Runner, deps};
use pz_nav::NavPlugin;
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_stages::{SimStage, WorldAgeHours};
use pz_world::view::ChunkPos;
use pz_world::zombie_map::{CHUNK_SQUARES, IntensityMask, IntensityTable, MapIntensity};
use pz_world::{
	ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldMap, WorldPlugin, WorldRecipe,
};
use pz_zombies::ecs::handoffs::LoadedChunks;
use pz_zombies::ecs::systems::read_loaded_chunks::read_loaded_chunks;
use pz_zombies::headless::update_population_directly;
use pz_zombies::logic::population::{
	PopulationEnv, PopulationOptions, PopulationSystem, PopulationTunables, SitsAgainstWall,
	ZombieHealth, ZombieLook,
};
use pz_zombies::{Population, ZombieLore, ZombieStats, ZombieTunables, ZombiesPlugin};

const SEED: u64 = 0x90_9090;
/// Where the player stands in each step and the world age in hours: the town, a little later, away, back, somewhere else.
const STEPS: [((f64, f64), f64); 5] = [
	((10640.5, 9400.5), 0.0),
	((10640.5, 9400.5), 0.01),
	((10710.5, 9400.5), 3.0),
	((10640.5, 9400.5), 30.0),
	((10640.5, 9520.5), 60.0),
];

/// The loaded set the scenario gives the step.
struct ScenarioLoaded(Vec<BTreeSet<ChunkPos>>);

/// Hands the loaded set of the step in place of the set a player would load.
fn scenario_loaded(
	scenario: Res<ScenarioLoaded>,
	time: Res<pz_entities::Time>,
	mut loaded: Out<LoadedChunks>,
) {
	loaded.0 = scenario.0[time.ticks() as usize].clone();
}

/// Puts [`scenario_loaded`] in the place of the system that reads the loaded set from the players' positions.
struct ScenarioPlugin;

impl Plugin for ScenarioPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ZombiesPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::World, scenario_loaded).replaces(read_loaded_chunks);
	}
}

fn real_world() -> Option<WorldMap> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no oracle install");
		return None;
	};
	let setup = ErosionSetup::default_in(&repo_root());
	WorldBuilder::build(WorldRecipe::new(&install, setup)).ok()
}

fn loaded_sets() -> Vec<BTreeSet<ChunkPos>> {
	let shape = pz_zombies::logic::population::LoadedAreaShape::default();
	STEPS.iter().map(|(place, _)| shape.union_around(&[*place])).collect()
}

fn load(
	world: &mut WorldMap,
	sets: &[BTreeSet<ChunkPos>],
) {
	for &(cx, cy) in sets.iter().flatten() {
		world.ensure_area(SquareArea::new(
			(cx * CHUNK_SQUARES, cy * CHUNK_SQUARES),
			((cx + 1) * CHUNK_SQUARES, (cy + 1) * CHUNK_SQUARES),
		));
	}
}

/// What the population decides about a zombie, sorted: where it stands and how it looks.
fn zombies_of(world: &World) -> Vec<String> {
	let mut query = world
		.query::<With<(&Position, &ZombieLook, &ZombieHealth, Option<&SitsAgainstWall>), &ZombieStats>>(
		);
	let mut zombies: Vec<String> = query.iter().map(|zombie| format!("{zombie:?}")).collect();
	zombies.sort();
	zombies
}

/// The harness's way: the rules called on a bare world, step by step.
fn run_directly(
	world: &WorldMap,
	sets: &[BTreeSet<ChunkPos>],
	options: PopulationOptions,
) -> Vec<Vec<String>> {
	let mask = IntensityMask::new(GOLDEN_SEED_TEXT, true);
	let intensity = MapIntensity::new(world, &mask);
	let (tunables, lore) = (ZombieTunables::default(), ZombieLore::STOCK);
	let env = PopulationEnv {
		world,
		intensity: &intensity,
		zombie_tunables: &tunables,
		lore: &lore,
	};
	let mut system = PopulationSystem::new(SEED, options, PopulationTunables::default());
	let mut entities = World::new();
	STEPS
		.iter()
		.zip(sets)
		.map(|(&(_, age), loaded)| {
			update_population_directly(&mut entities, &mut system, &env, (age, loaded));
			zombies_of(&entities)
		})
		.collect()
}

fn scheduler_over(
	world: WorldMap,
	sets: Vec<BTreeSet<ChunkPos>>,
	options: PopulationOptions,
) -> Runner {
	let mask = IntensityMask::new(GOLDEN_SEED_TEXT, true);
	let reader = MapIntensity::new(&world, &mask);
	let table = IntensityTable::read(&reader, sets.iter().flatten().copied());
	let mut app = App::new(&SimStage::ALL);
	app.resources.insert(Population::new(SEED, options, Box::new(table)));
	app.resources.insert(pz_stages::WorldSeedNumber(SEED));
	app.resources.insert(ScenarioLoaded(sets));
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	app.add_plugin(NavPlugin);
	app.add_plugin(ZombiesPlugin);
	app.add_plugin(ScenarioPlugin);
	app.finish().expect("the plugins plan")
}

#[test]
fn the_world_stage_systems_make_and_remove_the_zombies_the_rules_do() {
	let Some(mut world) = real_world() else {
		return;
	};
	let sets = loaded_sets();
	load(&mut world, &sets);
	let options = PopulationOptions::default();
	let directly = run_directly(&world, &sets, options.clone());
	eprintln!("zombies per step: {:?}", directly.iter().map(Vec::len).collect::<Vec<_>>());
	assert!(
		directly.iter().any(|zombies| !zombies.is_empty()),
		"the scenario never makes a zombie"
	);
	let mut runner = scheduler_over(world, sets, options);
	let through_systems: Vec<Vec<String>> = STEPS
		.iter()
		.map(|&(_, age)| {
			runner.resources.write::<WorldAgeHours>().expect("age").0 = age;
			runner.tick();
			zombies_of(&runner.world)
		})
		.collect();
	assert_eq!(directly, through_systems);
}
