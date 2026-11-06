//! Lines of sight through doors, windows and curtains of a hand-built world (spec `spec/render/vision.md` V2, V10, V11, V23).
//!
//! A wall runs along the north edge of row 8; the viewer stands south of it at (5, 10) and looks at (5, 6), north of it. What
//! stands in the opening at (5, 8) decides the result.

use pz_vision::{LineOptions, LineResult, line_clear};
use pz_world::fake::{FlatObject, flat_catalog};
use pz_world::{FlatWorld, ObjectKind};

const VIEWER: (i32, i32) = (5, 10);
const TARGET: (i32, i32) = (5, 6);
const WALL_ROW: i32 = 8;
const OPENING: (i32, i32) = (5, WALL_ROW);

fn world(opening: &[FlatObject]) -> FlatWorld {
	let tiles = flat_catalog(&[
		("grass", &[], &[]),
		("wall_n", &["collideN", "cutN"], &["WallN"]),
		("doorwall_n", &["collideN", "doorN", "cutN"], &["DoorWallN"]),
		("door_closed_n", &["doorN", "attachedN"], &[]),
		("door_open_n", &["doorN", "attachedN", "open"], &[]),
		("door_glass_n", &["doorN", "attachedN"], &["doorTrans"]),
		("window_n", &["windowN"], &["WindowN"]),
		("curtain_open_n", &["attachedN"], &[]),
		("curtain_closed_n", &["attachedN"], &["IsClosedState"]),
		("curtain_closed_s", &["attachedS"], &["IsClosedState"]),
	]);
	let mut world = FlatWorld::new(tiles);
	for y in 4..13 {
		for x in 2..9 {
			let wall = (y == WALL_ROW).then(|| FlatObject::plain("wall_n"));
			let objects: Vec<FlatObject> = if (x, y) == OPENING {
				let mut with_frame = vec![FlatObject::plain("doorwall_n")];
				with_frame.extend(opening.iter().cloned());
				with_frame
			} else {
				std::iter::once(FlatObject::plain("grass"))
					.chain(wall)
					.collect()
			};
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

fn line(opening: &[FlatObject]) -> LineResult {
	line_clear(&world(opening), TARGET, VIEWER, 0, LineOptions::default())
}

fn door(sprite: &str) -> FlatObject {
	FlatObject::of_kind(sprite, ObjectKind::Door)
}

fn curtain(sprite: &str) -> FlatObject {
	FlatObject::of_kind(sprite, ObjectKind::Curtain)
}

#[test]
fn a_wall_without_an_opening_blocks() {
	let blocked = line_clear(
		&world(&[]).with_square((5, 8, 0), &[FlatObject::plain("wall_n")]),
		TARGET,
		VIEWER,
		0,
		LineOptions::default(),
	);
	assert_eq!(blocked, LineResult::Blocked);
}

#[test]
fn v23_a_closed_wooden_door_blocks_and_an_open_one_lets_sight_through() {
	assert_eq!(line(&[door("door_closed_n")]), LineResult::Blocked);
	// An open door counts as standing on the other axis (V2): a line along the wall crosses it, a line through the
	// opening finds the door wall's opening clear.
	assert_eq!(line(&[door("door_open_n")]), LineResult::Clear);
	let open = world(&[door("door_open_n")]);
	let along_the_wall = line_clear(
		&open,
		(3, WALL_ROW),
		(7, WALL_ROW),
		0,
		LineOptions::default(),
	);
	assert_eq!(along_the_wall, LineResult::ClearThroughOpenDoor);
}

#[test]
fn v23_a_glass_door_lets_sight_through_closed() {
	assert_eq!(
		line(&[door("door_glass_n")]),
		LineResult::ClearThroughClosedDoor
	);
}

#[test]
fn the_lua_call_can_ignore_doors() {
	let options = LineOptions {
		ignore_doors: true,
		..LineOptions::default()
	};
	let result = line_clear(&world(&[door("door_closed_n")]), TARGET, VIEWER, 0, options);
	assert_eq!(result, LineResult::Clear);
}

#[test]
fn v10_a_window_lets_sight_through() {
	let window = FlatObject::of_kind("window_n", ObjectKind::Window);
	assert_eq!(line(&[window]), LineResult::ClearThroughWindow);
}

#[test]
fn v23_a_closed_curtain_blocks_a_window_and_an_open_one_does_not() {
	let window = || FlatObject::of_kind("window_n", ObjectKind::Window);
	assert_eq!(
		line(&[window(), curtain("curtain_open_n")]),
		LineResult::ClearThroughWindow
	);
	assert_eq!(
		line(&[window(), curtain("curtain_closed_n")]),
		LineResult::Blocked
	);
	assert_eq!(
		line(&[window(), curtain("curtain_closed_s")]),
		LineResult::Blocked
	);
}

#[test]
fn v23_a_closed_curtain_over_a_glass_door_blocks() {
	assert_eq!(
		line(&[door("door_glass_n"), curtain("curtain_closed_n")]),
		LineResult::Blocked
	);
}

#[test]
fn a_line_through_an_opening_is_clear_in_both_directions() {
	for opening in [door("door_open_n"), door("door_glass_n")] {
		let world = world(&[opening]);
		let forward = line_clear(&world, TARGET, VIEWER, 0, LineOptions::default());
		let back = line_clear(&world, VIEWER, TARGET, 0, LineOptions::default());
		assert!(!forward.is_blocked() && !back.is_blocked());
	}
}
