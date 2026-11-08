//! Doors and windows whose state the game changed, seen by the rules that run in a world: who can walk and climb through an edge
//! (spec `sim/doors-windows.md` D1, D1b, W1) and what a zombie does at a door the game opened (`sim/navigation.md` N17).

use pz_entities::hecs::World as Entities;
use pz_nav::collision::{can_climb_through, can_hop, can_step};
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::fake::{FlatObject, FlatWorld};
use pz_world::{ObjectKind, SquarePos, StateChange, Terrain};
use pz_zombies::headless::ZombieWorld as World;

#[path = "../examples/shared/zombie_scenes.rs"]
mod scenes;
use scenes::*;

/// The square that holds the north edge under test, and the square across that edge.
const HOLDER: (i32, i32, i32) = (40, 40, 0);
const ACROSS: (i32, i32, i32) = (40, 39, 0);
/// The tested object follows the floor in its square's list.
const TESTED: usize = 1;
const PLANK_HEALTH: i32 = 1000;

fn arena_with(object: FlatObject) -> FlatWorld {
	arena(&[(HOLDER.0, HOLDER.1, vec![object])])
}

fn door() -> FlatObject {
	FlatObject::of_kind("door_n", ObjectKind::Door)
}

fn window() -> FlatObject {
	FlatObject::of_kind("window_n", ObjectKind::Window)
}

fn change(
	world: &mut FlatWorld,
	entities: &mut Entities,
	changes: &[StateChange],
) {
	let mut editor = world.editor(entities);
	for change in changes {
		editor
			.change_object(SquarePos::from(HOLDER), TESTED, change)
			.expect("the change is allowed");
	}
}

fn open() -> StateChange {
	StateChange::Open {
		keys: vec![],
	}
}

fn plank() -> StateChange {
	StateChange::AddPlank {
		health: PLANK_HEALTH,
	}
}

/// What the rules say of the edge, both ways: whether a character walks across it, hops it and climbs through it.
fn edge_answers(world: &FlatWorld) -> [(bool, bool, bool); 2] {
	let (holder, across) = (SquarePos::from(HOLDER), SquarePos::from(ACROSS));
	[(holder, across), (across, holder)].map(|(from, to)| {
		(can_step(world, from, to), can_hop(world, from, to), can_climb_through(world, from, to))
	})
}

fn same_both_ways(answers: [(bool, bool, bool); 2]) -> (bool, bool, bool) {
	assert_eq!(answers[0], answers[1], "the answer is the same both ways");
	answers[0]
}

// spec: doors-windows D1: a shut door stops walking whatever its lock; an open door does not.
#[test]
fn a_door_stops_walking_exactly_while_it_is_shut() {
	let (mut world, mut entities) = (arena_with(door()), Entities::new());
	assert_eq!(same_both_ways(edge_answers(&world)), (false, false, false));
	change(&mut world, &mut entities, &[StateChange::LockWithKey]);
	assert!(!same_both_ways(edge_answers(&world)).0);
	change(&mut world, &mut entities, &[StateChange::Unlock, open()]);
	assert_eq!(same_both_ways(edge_answers(&world)), (true, false, false));
	change(&mut world, &mut entities, &[StateChange::Close]);
	assert!(!same_both_ways(edge_answers(&world)).0);
}

// spec: doors-windows D1b: any barricade, even an empty one, keeps an open door shut to walkers.
#[test]
fn a_barricade_stops_walking_through_an_open_door() {
	let (mut world, mut entities) = (arena_with(door()), Entities::new());
	change(&mut world, &mut entities, &[open(), StateChange::StartBarricade]);
	assert!(!same_both_ways(edge_answers(&world)).0);
	change(&mut world, &mut entities, &[plank(), plank(), plank(), plank()]);
	assert!(!same_both_ways(edge_answers(&world)).0);
	for _ in 0..4 {
		change(&mut world, &mut entities, &[StateChange::RemovePlank]);
	}
	assert!(same_both_ways(edge_answers(&world)).0);
}

// spec: doors-windows W1, W3 (movement): every window edge can be hopped; only an open, smashed or glass-free window with no
// barricade is walked or climbed through; the locks change nothing.
#[test]
fn a_window_lets_a_character_through_only_with_an_opening_and_no_barricade() {
	let through = (true, true, true);
	let shut = (false, true, false);
	let cases = vec![
		(vec![], shut),
		(vec![StateChange::Lock], shut),
		(vec![open()], through),
		(vec![StateChange::SmashGlass], through),
		(vec![StateChange::SmashGlass, StateChange::RemoveGlass], through),
		(vec![open(), StateChange::StartBarricade], shut),
		(vec![open(), plank()], shut),
		(vec![open(), StateChange::Lock], through),
	];
	for (changes, wanted) in cases {
		let (mut world, mut entities) = (arena_with(window()), Entities::new());
		change(&mut world, &mut entities, &changes);
		assert_eq!(same_both_ways(edge_answers(&world)), wanted, "{changes:?}");
	}
}

// spec: navigation N17: a zombie meets a shut door and stands; the same zombie walks through a door the game has opened.
#[test]
fn a_zombie_walks_through_a_door_the_game_opened_and_stops_at_one_it_did_not() {
	let ends_at = |opened: bool| {
		let mut world = crossing_arena(vec![door()]);
		if opened {
			open_the_door_at_the_start(&mut world);
		}
		let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
		let player = player_at(&mut world, 40.5, 42.5);
		chaser(&mut world, zombie, player);
		run_seconds(&mut world, 30.0);
		position(&world, zombie).y
	};
	let shut = ends_at(false);
	assert!(shut < 40.0 && shut > 39.0, "stood at the door: {shut}");
	let through = ends_at(true);
	assert!(through > 41.0, "walked through: {through}");
}

/// The opening is recorded the way a rule of the game does; it is applied at the boundary of the first tick.
fn open_the_door_at_the_start(world: &mut World) {
	let mut commands = world.runner.resources.write::<WorldCommands>().expect("the recorded edits");
	commands.record(WorldEdit::ChangeObject {
		pos: SquarePos::from(HOLDER),
		index: TESTED,
		change: open(),
	});
}

// time-and-determinism: the same recorded changes give the same states and the same revisions in two worlds.
#[test]
fn two_worlds_given_the_same_changes_agree_on_every_state() {
	let run = || {
		let mut world = crossing_arena(vec![door()]);
		open_the_door_at_the_start(&mut world);
		world.run_ticks(3);
		let terrain = world.runner.resources.read::<Terrain>().expect("terrain");
		let view = terrain.view();
		let square = view.square(SquarePos::from(HOLDER)).expect("the square");
		let state = view.object_state(square.object(TESTED).expect("the door"));
		let revision = view.chunk(SquarePos::from(HOLDER).chunk()).map(|c| c.revision());
		(state, revision, view.revision())
	};
	assert_eq!(run(), run());
}
