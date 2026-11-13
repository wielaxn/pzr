//! The systems of the World stage on the scheduler: a request to change an object becomes an edit, the edit is applied at the boundary
//! (the object gets an entity and the new state), a refused edit is kept, and nothing runs while nothing is asked.

use pz_entities::App;
use pz_stages::SimStage;
use pz_world::ecs::components::{CurrentState, WorldObject};
use pz_world::ecs::resources::chunk_demand::ChunkDemand;
use pz_world::ecs::resources::refused_edits::RefusedEdits;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{
	DoorLock, ObjectKind, ObjectState, SquareArea, SquarePos, StateChange, Terrain, WorldPlugin,
};

const DOOR_SQUARE: (i32, i32, i32) = (2, 2, 0);
const DOOR: usize = 1;

fn world_with_a_door() -> FlatWorld {
	let tiles = flat_catalog(&[
		("floor", &["solidfloor"], &[]),
		("door_shut", &["collideN", "doorN"], &[]),
	]);
	FlatWorld::new(tiles).with_square(
		DOOR_SQUARE,
		&[FlatObject::plain("floor"), FlatObject::of_kind("door_shut", ObjectKind::Door)],
	)
}

fn app() -> pz_entities::Runner {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world_with_a_door())));
	app.finish().expect("the world plugin plans")
}

fn ask(
	runner: &pz_entities::Runner,
	change: StateChange,
) {
	let mut requests = runner.resources.write::<StateRequests>().expect("requests");
	requests.0.push(StateRequest {
		pos: SquarePos::from(DOOR_SQUARE),
		index: DOOR,
		change,
	});
}

fn door_is_open(runner: &pz_entities::Runner) -> bool {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	let square = view.square(SquarePos::from(DOOR_SQUARE)).expect("square");
	let object = square.object(DOOR).expect("door");
	match view.object_state(object) {
		ObjectState::Door(door) => door.open,
		other => panic!("not a door: {other:?}"),
	}
}

#[test]
fn a_request_to_open_a_door_is_applied_at_the_boundary() {
	let mut runner = app();
	assert!(!door_is_open(&runner));
	ask(
		&runner,
		StateChange::Open {
			keys: vec![],
		},
	);
	runner.tick();
	assert!(door_is_open(&runner), "the door opened");
	let promoted = runner.world.query::<(&WorldObject, &CurrentState)>().iter().count();
	assert_eq!(promoted, 1, "the door got an entity holding its state");
	assert!(runner.resources.read::<StateRequests>().expect("requests").0.is_empty());
}

#[test]
fn a_refused_change_is_kept_and_the_door_stays_as_it_was() {
	let mut runner = app();
	ask(&runner, StateChange::Lock);
	runner.tick();
	ask(
		&runner,
		StateChange::Open {
			keys: vec![],
		},
	);
	runner.tick();
	assert!(!door_is_open(&runner), "a locked door does not open without its key");
	let refused = runner.resources.write::<RefusedEdits>().expect("refused").take();
	assert_eq!(refused.len(), 1);
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	let object = view.square(SquarePos::from(DOOR_SQUARE)).unwrap().object(DOOR).unwrap();
	assert!(matches!(
		view.object_state(object),
		ObjectState::Door(door) if door.lock == DoorLock::Locked
	));
}

#[test]
fn a_tick_with_nothing_asked_changes_nothing() {
	let mut runner = app();
	let revision = runner.resources.read::<Terrain>().expect("terrain").view().revision();
	runner
		.resources
		.write::<ChunkDemand>()
		.expect("demand")
		.areas
		.push(SquareArea::new((0, 0), (8, 8)));
	runner.tick();
	runner.tick();
	assert_eq!(runner.resources.read::<Terrain>().expect("terrain").view().revision(), revision);
	assert!(runner.world.query::<&WorldObject>().iter().next().is_none());
}

/// The built world, when the install is on this machine: the demanded chunks are made in the World stage and not before.
#[test]
fn the_chunks_of_a_demanded_area_are_made_in_the_world_stage() {
	use pz_probe_kit::config::{oracle_install, repo_root};
	use pz_world::{BasementSource, ErosionSetup, WorldBuilder, WorldRecipe};

	let Ok(install) = oracle_install() else {
		eprintln!("skipped: the install is not available");
		return;
	};
	let mut recipe = WorldRecipe::new(install, ErosionSetup::default_in(&repo_root()));
	recipe.basements = BasementSource::Off;
	let map = WorldBuilder::build(recipe).expect("the world builds");
	let plugin = WorldPlugin::with_terrain(Terrain::new(map));
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(plugin);
	let mut runner = app.finish().expect("the world plugin plans");
	let loaded = |runner: &pz_entities::Runner| {
		runner.resources.read::<Terrain>().expect("terrain").view().loaded_chunks().count()
	};
	assert_eq!(loaded(&runner), 0, "building a world makes no chunk");
	runner
		.resources
		.write::<ChunkDemand>()
		.expect("demand")
		.areas
		.push(SquareArea::new((10_688, 9_376), (10_704, 9_392)));
	runner.tick();
	assert!(loaded(&runner) > 0, "the demanded area has its chunks");
}
