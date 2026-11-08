//! Sight through doors, windows and curtains whose state the game changed (spec `spec/sim/doors-windows.md` D1, D1b, W1, W5), read
//! through the world's `object_state` after edits made with the world editor.
//!
//! The wall and opening are those of `line_through_openings.rs`: the viewer stands south of the wall at (5, 10), the target is north of
//! it at (5, 6), and what stands in the opening at (5, 8) decides the result.

use pz_vision::{LineOptions, LineResult, line_clear};
use pz_world::fake::{FlatObject, flat_catalog};
use pz_world::types::Entities;
use pz_world::{FlatWorld, ObjectKind, SquarePos, StateChange};

const VIEWER: (i32, i32) = (5, 10);
const TARGET: (i32, i32) = (5, 6);
const WALL_ROW: i32 = 8;
const OPENING: (i32, i32, i32) = (5, WALL_ROW, 0);
/// Where the opening's objects sit in its list: the wall piece with the gap comes first.
const DOOR: usize = 1;
const WINDOW: usize = 1;
const CURTAIN: usize = 2;
const PLANK_HEALTH: i32 = 1000;

fn world(opening: &[FlatObject]) -> FlatWorld {
	let tiles = flat_catalog(&[
		("grass", &[], &[]),
		("wall_n", &["collideN", "cutN"], &["WallN"]),
		("doorwall_n", &["collideN", "doorN", "cutN"], &["DoorWallN"]),
		("door_closed_n", &["doorN", "attachedN"], &[]),
		("door_open_n", &["doorN", "attachedN", "open"], &[]),
		("window_n", &["windowN"], &["WindowN"]),
		("curtain_open_n", &["attachedN"], &[]),
	]);
	let mut world = FlatWorld::new(tiles);
	for y in 4..13 {
		for x in 2..9 {
			let wall = (y == WALL_ROW).then(|| FlatObject::plain("wall_n"));
			let objects: Vec<FlatObject> = if (x, y, 0) == OPENING {
				let mut with_frame = vec![FlatObject::plain("doorwall_n")];
				with_frame.extend(opening.iter().cloned());
				with_frame
			} else {
				std::iter::once(FlatObject::plain("grass")).chain(wall).collect()
			};
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

/// A world with the entity store its edits promote objects into.
struct Scene {
	world: FlatWorld,
	entities: Entities,
}

fn scene(opening: &[FlatObject]) -> Scene {
	Scene {
		world: world(opening),
		entities: Entities::new(),
	}
}

fn door_in_the_opening(sprite: &str) -> Scene {
	scene(&[FlatObject::of_kind(sprite, ObjectKind::Door)])
}

fn window_with_curtain() -> Scene {
	scene(&[
		FlatObject::of_kind("window_n", ObjectKind::Window),
		FlatObject::of_kind("curtain_open_n", ObjectKind::Curtain),
	])
}

fn change(
	scene: &mut Scene,
	index: usize,
	changes: &[StateChange],
) {
	let mut editor = scene.world.editor(&mut scene.entities);
	for change in changes {
		editor
			.change_object(SquarePos::from(OPENING), index, change)
			.expect("the change is allowed");
	}
}

fn planks(count: usize) -> Vec<StateChange> {
	vec![
		StateChange::AddPlank {
			health: PLANK_HEALTH
		};
		count
	]
}

fn see(
	scene: &Scene,
	ignore_doors: bool,
) -> LineResult {
	let options = LineOptions {
		ignore_doors,
		..LineOptions::default()
	};
	line_clear(&scene.world, TARGET, VIEWER, 0, options)
}

// spec: D1: a door the game opens lets sight through and shutting it again blocks, whatever the picture says.
#[test]
fn opening_and_shutting_a_door_changes_sight() {
	let mut world = door_in_the_opening("door_closed_n");
	assert_eq!(see(&world, false), LineResult::Blocked);
	change(
		&mut world,
		DOOR,
		&[StateChange::Open {
			keys: vec![],
		}],
	);
	assert_eq!(see(&world, false), LineResult::Clear);
	change(&mut world, DOOR, &[StateChange::Close]);
	assert_eq!(see(&world, false), LineResult::Blocked);
	let mut drawn_open = door_in_the_opening("door_open_n");
	assert_eq!(see(&drawn_open, false), LineResult::Clear);
	change(&mut drawn_open, DOOR, &[StateChange::Close]);
	assert_eq!(see(&drawn_open, false), LineResult::Blocked);
}

// spec: D1b: from 3 planks a barricade stops sight on an open door too and when doors are ignored; 1 or 2 planks change nothing.
#[test]
fn three_planks_stop_sight_through_a_door_whatever_its_state() {
	for planked in 0..=4 {
		let mut world = door_in_the_opening("door_closed_n");
		change(&mut world, DOOR, &planks(planked));
		let ignoring = see(&world, true);
		let wanted_ignoring = if planked >= 3 {
			LineResult::Blocked
		} else {
			LineResult::Clear
		};
		assert_eq!(ignoring, wanted_ignoring, "{planked} planks, doors ignored");
		assert_eq!(see(&world, false), LineResult::Blocked, "{planked} planks, shut");
		change(
			&mut world,
			DOOR,
			&[StateChange::Open {
				keys: vec![],
			}],
		);
		let wanted_open = if planked >= 3 {
			LineResult::Blocked
		} else {
			LineResult::Clear
		};
		assert_eq!(see(&world, false), wanted_open, "{planked} planks, open");
	}
}

// spec: D1b, B2: a metal sheet stops sight, metal bars do not.
#[test]
fn a_metal_sheet_stops_sight_and_bars_do_not() {
	let mut sheet = door_in_the_opening("door_closed_n");
	change(
		&mut sheet,
		DOOR,
		&[
			StateChange::Open {
				keys: vec![],
			},
			StateChange::AddMetalSheet {
				health: 5000,
			},
		],
	);
	assert_eq!(see(&sheet, false), LineResult::Blocked);
	let mut bars = door_in_the_opening("door_closed_n");
	change(
		&mut bars,
		DOOR,
		&[
			StateChange::Open {
				keys: vec![],
			},
			StateChange::AddMetalBars {
				health: 5000,
			},
		],
	);
	assert_eq!(see(&bars, false), LineResult::Clear);
}

// spec: W1: glass stops no sight in any state; 3 planks or a sheet do.
#[test]
fn a_window_stops_sight_only_behind_three_planks() {
	let mut window = window_with_curtain();
	assert_eq!(see(&window, false), LineResult::ClearThroughWindow);
	change(&mut window, WINDOW, &[StateChange::SmashGlass]);
	assert_eq!(see(&window, false), LineResult::ClearThroughWindow);
	change(&mut window, WINDOW, &planks(2));
	assert_eq!(see(&window, false), LineResult::ClearThroughWindow);
	change(&mut window, WINDOW, &planks(1));
	assert_eq!(see(&window, false), LineResult::Blocked);
	change(&mut window, WINDOW, &[StateChange::RemovePlank]);
	assert_eq!(see(&window, false), LineResult::ClearThroughWindow);
}

// spec: W5: a curtain drawn shut stops sight, open it does not.
#[test]
fn a_curtain_drawn_by_the_game_stops_sight_through_its_window() {
	let mut window = window_with_curtain();
	change(
		&mut window,
		CURTAIN,
		&[StateChange::SetCurtain {
			open: false,
		}],
	);
	assert_eq!(see(&window, false), LineResult::Blocked);
	change(
		&mut window,
		CURTAIN,
		&[StateChange::SetCurtain {
			open: true,
		}],
	);
	assert_eq!(see(&window, false), LineResult::ClearThroughWindow);
}
