//! The net layer as a reader of what changed in the world (ecs.md 9.5): a chunk is reported when the net layer has not seen its revision,
//! once per change, and only while a client is connected.

use std::net::{Ipv4Addr, SocketAddrV4};

use pz_entities::hecs::Entity;
use pz_entities::{App, In, Plugin, PluginCtx, PluginKey, ResMut, Runner, deps};
use pz_net::NetPlugin;
use pz_net::ServerOptions;
use pz_net::ecs::handoffs::ChangedChunks;
use pz_net::ecs::resources::sessions::Sessions;
use pz_stages::SimStage;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{ObjectKind, SquarePos, StateChange, Terrain, WorldPlugin};

const CLIENT: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 50001);
const DOOR_INDEX: usize = 1;

fn door_square() -> SquarePos {
	SquarePos::from((2, 2, 0))
}

/// Keeps the chunks the net layer reported in each tick.
#[derive(Default)]
struct Reported(Vec<Vec<(i32, i32)>>);

fn keep_reported(
	changed: In<ChangedChunks>,
	mut reported: ResMut<Reported>,
) {
	reported.0.push(changed.0.clone());
}

struct Watcher;

impl Plugin for Watcher {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![NetPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(Reported::default());
		ctx.add_system(SimStage::Net, keep_reported);
	}
}

fn runner() -> Runner {
	let tiles = flat_catalog(&[
		("floor", &["solidfloor"], &[]),
		("door_shut", &["collideN", "doorN"], &[]),
	]);
	let objects = [FlatObject::plain("floor"), FlatObject::of_kind("door_shut", ObjectKind::Door)];
	let world = FlatWorld::new(tiles).with_square(door_square(), &objects);
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	app.add_plugin(NetPlugin::new(
		ServerOptions::default(),
		Box::new(pz_net::ReplayContent::default()),
		0,
	));
	app.add_plugin(Watcher);
	app.finish().expect("the plugins plan")
}

fn connect_a_client(runner: &Runner) {
	runner.resources.write::<Sessions>().expect("sessions").0.insert(CLIENT, Entity::DANGLING);
}

fn open_the_door(runner: &mut Runner) {
	runner.resources.write::<StateRequests>().expect("requests").0.push(StateRequest {
		pos: door_square(),
		index: DOOR_INDEX,
		change: StateChange::Open {
			keys: vec![],
		},
	});
}

fn reported_in_last_tick(runner: &Runner) -> Vec<(i32, i32)> {
	runner.resources.read::<Reported>().expect("reported").0.last().cloned().unwrap_or_default()
}

#[test]
fn a_chunk_is_reported_when_its_revision_is_new_and_not_again_until_it_changes() {
	let mut runner = runner();
	connect_a_client(&runner);
	runner.tick();
	let first = reported_in_last_tick(&runner);
	assert_eq!(first, vec![(0, 0)], "the first look sees the loaded chunk as changed");
	runner.tick();
	assert!(reported_in_last_tick(&runner).is_empty(), "nothing changed since");

	open_the_door(&mut runner);
	runner.tick();
	assert_eq!(
		reported_in_last_tick(&runner),
		vec![(0, 0)],
		"the edit raised the chunk's revision"
	);
	runner.tick();
	assert!(reported_in_last_tick(&runner).is_empty());
}

#[test]
fn nothing_is_read_while_no_client_is_connected() {
	let mut runner = runner();
	runner.tick();
	assert!(runner.resources.read::<Reported>().expect("reported").0.iter().all(Vec::is_empty));
}
