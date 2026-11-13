//! Commands applied at the boundary of a stage (the scheduler's part: recording in a system, applying after the stage): overwriting one
//! component of existing entities in every stage, and spawning entities in one stage and despawning them in the next. The world is a few
//! hundred entities, so the store does not dominate.

use pz_entities::hecs::Entity;
use pz_entities::{App, Commands, Plugin, PluginCtx, Res, ResMut, Runner, StageId};

use crate::stats::{group_header, measure, quick, row};

pub const STAGES: usize = 13;
const ENTITIES: usize = 500;
const COMMANDS: [usize; 3] = [0, 10, 1000];
const COMMANDS_QUICK: [usize; 2] = [0, 1000];

struct Counter(#[allow(dead_code)] u32);
struct Targets(Vec<Entity>);
/// Commands recorded per system.
struct Load(usize);
struct Spawned(Vec<Entity>);

fn insert_counters(
	mut commands: Commands<'_>,
	targets: Res<Targets>,
	load: Res<Load>,
) {
	for i in 0..load.0 {
		commands.insert_one(targets.0[i % targets.0.len()], Counter(i as u32));
	}
}

fn spawn_counters(
	mut commands: Commands<'_>,
	load: Res<Load>,
	mut spawned: ResMut<Spawned>,
) {
	for i in 0..load.0 {
		spawned.0.push(commands.spawn((Counter(i as u32),)));
	}
}

fn despawn_counters(
	mut commands: Commands<'_>,
	mut spawned: ResMut<Spawned>,
) {
	for entity in spawned.0.drain(..) {
		commands.despawn(entity);
	}
}

struct InsertPlugin;

impl Plugin for InsertPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for stage in 0..STAGES {
			ctx.add_system(StageId(stage), insert_counters)
				.named(&format!("insert_counters{stage}"));
		}
	}
}

struct SpawnDespawnPlugin;

impl Plugin for SpawnDespawnPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(StageId(0), spawn_counters);
		ctx.add_system(StageId(1), despawn_counters);
	}
}

fn app_with(
	stages: usize,
	load: usize,
) -> App {
	let stage_list: Vec<StageId> = (0..stages).map(StageId).collect();
	let mut app = App::new(&stage_list);
	let targets: Vec<Entity> =
		(0..ENTITIES).map(|i| app.world.spawn((Counter(i as u32),))).collect();
	app.resources.insert(Targets(targets));
	app.resources.insert(Load(load));
	app.resources.insert(Spawned(Vec::new()));
	app
}

pub fn insert_runner(load: usize) -> Runner {
	let mut app = app_with(STAGES, load);
	app.add_plugin(InsertPlugin);
	app.finish().expect("the plan is valid")
}

pub fn spawn_runner(load: usize) -> Runner {
	let mut app = app_with(2, load);
	app.add_plugin(SpawnDespawnPlugin);
	app.finish().expect("the plan is valid")
}

pub fn run() {
	group_header(&format!("Commands at stage boundaries ({ENTITIES} entities; serial fast path)"));
	let loads: &[usize] = if quick() {
		&COMMANDS_QUICK
	} else {
		&COMMANDS
	};
	for &load in loads {
		let mut runner = insert_runner(load);
		row(
			&format!(
				"{STAGES} stages, {load} overwrites recorded in each, applied at each boundary"
			),
			&measure(|| runner.tick(), None),
		);
	}
	for &load in loads {
		let mut runner = spawn_runner(load);
		row(
			&format!("{load} spawns in stage 0, {load} despawns in stage 1"),
			&measure(|| runner.tick(), None),
		);
	}
}
