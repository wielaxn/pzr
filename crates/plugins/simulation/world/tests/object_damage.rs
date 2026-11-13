//! Damage asked of doors and windows in the World stage: it is taken from the object's health, and an object whose health is gone breaks
//! (spec `sim/doors-windows.md` D2, D7, W2, W4).

use pz_entities::{App, Runner};
use pz_stages::SimStage;
use pz_world::ecs::resources::object_health::{
	DOOR_HEALTH, DamageTarget, ObjectDamage, ObjectDamageRequests, ObjectHealth, WINDOW_HEALTH,
};
use pz_world::ecs::resources::refused_edits::RefusedEdits;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_world::{ObjectKind, ObjectState, SquarePos, StateChange, Terrain, WorldPlugin};

const WINDOW_SQUARE: (i32, i32, i32) = (2, 2, 0);
const DOOR_SQUARE: (i32, i32, i32) = (4, 2, 0);
const FLOOR_ONLY_SQUARE: (i32, i32, i32) = (6, 2, 0);
const OBJECT: usize = 1;

fn runner() -> Runner {
	let tiles = flat_catalog_with_types(&[
		("floor", None, &["solidfloor"], &[]),
		("window_n", None, &["windowN", "WindowN"], &[]),
		("door_n", Some("doorN"), &["collideN", "doorN"], &[]),
	]);
	let world = FlatWorld::new(tiles)
		.with_square(
			WINDOW_SQUARE,
			&[FlatObject::plain("floor"), FlatObject::of_kind("window_n", ObjectKind::Window)],
		)
		.with_square(
			DOOR_SQUARE,
			&[FlatObject::plain("floor"), FlatObject::of_kind("door_n", ObjectKind::Door)],
		)
		.with_square(FLOOR_ONLY_SQUARE, &[FlatObject::plain("floor"), FlatObject::plain("floor")]);
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	app.finish().expect("the world plugin plans")
}

fn hurt(
	runner: &Runner,
	square: (i32, i32, i32),
	amount: i32,
) {
	let mut requests = runner.resources.write::<ObjectDamageRequests>().expect("damage requests");
	requests.0.push(ObjectDamage {
		pos: SquarePos::from(square),
		index: OBJECT,
		amount,
		target: DamageTarget::Object,
	});
}

fn health_left(
	runner: &Runner,
	square: (i32, i32, i32),
) -> Option<i32> {
	runner
		.resources
		.read::<ObjectHealth>()
		.expect("object health")
		.left((SquarePos::from(square), OBJECT))
}

fn window_is_smashed(runner: &Runner) -> bool {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	let square = view.square(SquarePos::from(WINDOW_SQUARE)).expect("square");
	match view.object_state(square.object(OBJECT).expect("window")) {
		ObjectState::Window(window) => window.smashed,
		other => panic!("not a window: {other:?}"),
	}
}

fn objects_in(
	runner: &Runner,
	square: (i32, i32, i32),
) -> usize {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	view.square(SquarePos::from(square)).expect("square").objects().count()
}

// spec W2: a window has 50 health; 17 hits of 3 break it, and the break is the glass smashing.
#[test]
fn a_window_takes_damage_and_smashes_when_its_health_is_gone() {
	let mut runner = runner();
	for _ in 0..16 {
		hurt(&runner, WINDOW_SQUARE, 3);
	}
	runner.tick();
	assert_eq!(health_left(&runner, WINDOW_SQUARE), Some(WINDOW_HEALTH - 48));
	assert!(!window_is_smashed(&runner));
	hurt(&runner, WINDOW_SQUARE, 3);
	runner.tick();
	assert_eq!(health_left(&runner, WINDOW_SQUARE), Some(-1));
	assert!(window_is_smashed(&runner), "the glass is gone in the tick the health is");
}

// spec W4: a smashed window keeps its health and takes no more damage; the edit is not asked for twice.
#[test]
fn a_broken_window_takes_no_more_damage() {
	let mut runner = runner();
	hurt(&runner, WINDOW_SQUARE, 60);
	runner.tick();
	hurt(&runner, WINDOW_SQUARE, 60);
	runner.tick();
	assert_eq!(health_left(&runner, WINDOW_SQUARE), Some(-10));
	assert!(runner.resources.write::<RefusedEdits>().expect("refused").take().is_empty());
}

// spec D2, D7: a door has 500 health and is removed from its square by the hit that takes it to 0 or below.
#[test]
fn a_door_is_removed_when_its_health_is_gone() {
	let mut runner = runner();
	hurt(&runner, DOOR_SQUARE, 499);
	runner.tick();
	assert_eq!(health_left(&runner, DOOR_SQUARE), Some(DOOR_HEALTH - 499));
	assert_eq!(objects_in(&runner, DOOR_SQUARE), 2);
	hurt(&runner, DOOR_SQUARE, 1);
	runner.tick();
	assert_eq!(objects_in(&runner, DOOR_SQUARE), 1, "only the floor is left");
	assert_eq!(health_left(&runner, DOOR_SQUARE), None, "the removed door's health is forgotten");
}

#[test]
fn damage_to_other_objects_or_empty_squares_changes_nothing() {
	let mut runner = runner();
	hurt(&runner, FLOOR_ONLY_SQUARE, 100);
	hurt(&runner, (30, 30, 0), 100);
	runner.tick();
	assert_eq!(health_left(&runner, FLOOR_ONLY_SQUARE), None);
	assert_eq!(objects_in(&runner, FLOOR_ONLY_SQUARE), 2);
	assert!(runner.resources.read::<ObjectDamageRequests>().expect("requests").0.is_empty());
}

fn ask_for(
	runner: &Runner,
	square: (i32, i32, i32),
	change: StateChange,
) {
	runner.resources.write::<StateRequests>().expect("state requests").0.push(StateRequest {
		pos: SquarePos::from(square),
		index: OBJECT,
		change,
	});
}

fn door_barricade_health(runner: &Runner) -> Option<i32> {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	let square = view.square(SquarePos::from(DOOR_SQUARE)).expect("square");
	match view.object_state(square.object(OBJECT).expect("door")) {
		ObjectState::Door(door) => door.barricade.map(|barricade| barricade.health()),
		other => panic!("not a door: {other:?}"),
	}
}

fn hurt_barricade(
	runner: &Runner,
	amount: i32,
) {
	let mut requests = runner.resources.write::<ObjectDamageRequests>().expect("damage requests");
	requests.0.push(ObjectDamage {
		pos: SquarePos::from(DOOR_SQUARE),
		index: OBJECT,
		amount,
		target: DamageTarget::Barricade,
	});
}

// spec zombie-behaviour F4: a thump on a barricaded door hurts the planks (1000 to 995 in six thumps of 3) and the door behind loses nothing.
#[test]
fn a_thump_on_a_barricade_hurts_the_barricade_and_not_the_door() {
	let mut runner = runner();
	ask_for(&runner, DOOR_SQUARE, StateChange::StartBarricade);
	for _ in 0..4 {
		ask_for(
			&runner,
			DOOR_SQUARE,
			StateChange::AddPlank {
				health: 1000,
			},
		);
	}
	runner.tick();
	assert_eq!(door_barricade_health(&runner), Some(1000));
	for _ in 0..6 {
		hurt_barricade(&runner, 3);
	}
	runner.tick();
	runner.tick();
	assert_eq!(door_barricade_health(&runner), Some(995));
	assert_eq!(health_left(&runner, DOOR_SQUARE), None, "the door behind loses nothing");
}

// spec zombie-behaviour F4: a wall piece of 300 loses an eighth of a point per damage of one eighth; breaking it is not measured.
#[test]
fn a_wall_piece_loses_eighths_and_breaks_nothing() {
	let mut runner = runner();
	for _ in 0..16 {
		let mut requests =
			runner.resources.write::<ObjectDamageRequests>().expect("damage requests");
		requests.0.push(ObjectDamage {
			pos: SquarePos::from(FLOOR_ONLY_SQUARE),
			index: OBJECT,
			amount: 1,
			target: DamageTarget::WallPiece,
		});
	}
	runner.tick();
	assert_eq!(health_left(&runner, FLOOR_ONLY_SQUARE), Some(298));
	assert_eq!(objects_in(&runner, FLOOR_ONLY_SQUARE), 2);
}
