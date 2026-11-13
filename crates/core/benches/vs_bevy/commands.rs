//! Commands applied at the end of a stage, for bevy: the same two workloads as `scheduler/commands.rs`. A system records commands; bevy
//! applies them at the sync point after it (the end of the schedule, here, since every stage is a schedule of its own).

use bevy_ecs::prelude::{Commands, Component, Entity, Res, ResMut, Resource, World};

use crate::schedule_set::{Bevy, BevyApp};

const ENTITIES: usize = 500;

#[derive(Component)]
struct Counter(#[allow(dead_code)] u32);
#[derive(Resource)]
struct Targets(Vec<Entity>);
#[derive(Resource)]
struct Load(usize);
#[derive(Resource)]
struct Spawned(Vec<Entity>);

fn insert_counters(
	mut commands: Commands,
	targets: Res<Targets>,
	load: Res<Load>,
) {
	for i in 0..load.0 {
		commands.entity(targets.0[i % targets.0.len()]).insert(Counter(i as u32));
	}
}

fn spawn_counters(
	mut commands: Commands,
	load: Res<Load>,
	mut spawned: ResMut<Spawned>,
) {
	for i in 0..load.0 {
		spawned.0.push(commands.spawn(Counter(i as u32)).id());
	}
}

fn despawn_counters(
	mut commands: Commands,
	mut spawned: ResMut<Spawned>,
) {
	for entity in spawned.0.drain(..) {
		commands.entity(entity).despawn();
	}
}

fn world_with(load: usize) -> World {
	let mut world = World::new();
	let targets: Vec<Entity> = (0..ENTITIES).map(|i| world.spawn(Counter(i as u32)).id()).collect();
	world.insert_resource(Targets(targets));
	world.insert_resource(Load(load));
	world.insert_resource(Spawned(Vec::new()));
	world
}

fn ready(mut app: BevyApp) -> BevyApp {
	app.initialize();
	app.tick();
	app
}

/// `stages` schedules each with one system that records `load` overwrites of a component.
pub fn insert_app(
	stages: usize,
	load: usize,
	executor: Bevy,
) -> BevyApp {
	let mut app = BevyApp::new(world_with(load), stages, executor);
	for schedule in &mut app.schedules {
		schedule.add_systems(insert_counters);
	}
	ready(app)
}

/// Two schedules: the first records `load` spawns, the second `load` despawns of them.
pub fn spawn_app(
	load: usize,
	executor: Bevy,
) -> BevyApp {
	let mut app = BevyApp::new(world_with(load), 2, executor);
	app.schedules[0].add_systems(spawn_counters);
	app.schedules[1].add_systems(despawn_counters);
	ready(app)
}
