//! The walk against a house front with shuttered windows and porch posts (spec `sim/object-collision.md`, "Window shutters and porch posts"; the stock's
//! measured walks `porch_*`, 63 of 63 equal to ours): the wall pieces and windows stop the crossing of their edge whatever shutter or grime is attached
//! to them, and a porch post that carries no collision flag is walked through. The real-map test is skipped with a message without the install.

use pz_collision::{Blocker, CollisionView, TerrainCollision};
use pz_core::local_config::{oracle_install, repo_root};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{ErosionSetup, ObjectKind, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldRecipe};

/// The south front of a house in the start map: a row of squares each holding a north-edge wall piece, with two windows (shuttered, dark blue), a door and
/// two porch posts, a patio of stone tiles in front.
const FRONT_ROW: i32 = 9490;
const FRONT_FIRST: i32 = 10760;
const FRONT_LAST: i32 = 10769;
const DOOR_SQUARE: i32 = 10764;
const WINDOW_SQUARES: [i32; 2] = [10761, 10767];
const POST_SQUARES: [i32; 2] = [10763, 10766];

fn real_terrain() -> Option<Terrain> {
	let install = oracle_install().ok()?;
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut map = WorldBuilder::build(WorldRecipe::new(&install, setup)).ok()?;
	map.ensure_area(SquareArea::around(FRONT_FIRST + 5, FRONT_ROW, 14));
	Some(Terrain::new(map))
}

#[test]
fn every_square_of_the_shuttered_front_stops_a_walk_across_its_north_edge() {
	let Some(terrain) = real_terrain() else {
		eprintln!("skipped: no install");
		return;
	};
	let world = terrain.view();
	let view = TerrainCollision::new(&*world, 0);
	for x in FRONT_FIRST..=FRONT_LAST {
		let blocker = view.edge_blocker((x, FRONT_ROW), (x, FRONT_ROW - 1));
		assert!(blocker.is_some(), "the north edge of ({x}, {FRONT_ROW}) must stop a walk");
		if x == DOOR_SQUARE {
			assert_eq!(blocker, Some(Blocker::ClosedDoor), "the shut front door");
		} else if WINDOW_SQUARES.contains(&x) {
			assert!(matches!(blocker, Some(Blocker::Wall | Blocker::Window)), "window square {x}: {blocker:?}");
		} else {
			assert_eq!(blocker, Some(Blocker::Wall), "square {x}");
		}
		assert_eq!(view.edge_blocker((x, FRONT_ROW - 1), (x, FRONT_ROW)), blocker, "the edge is the same from the other side");
	}
}

#[test]
fn the_squares_in_front_of_the_wall_and_its_porch_posts_can_be_walked_along_and_into() {
	let Some(terrain) = real_terrain() else {
		eprintln!("skipped: no install");
		return;
	};
	let world = terrain.view();
	let view = TerrainCollision::new(&*world, 0);
	for x in FRONT_FIRST..=FRONT_LAST {
		assert!(!view.square_blocked((x, FRONT_ROW)), "({x}, {FRONT_ROW}) must be enterable");
		if x > FRONT_FIRST {
			assert_eq!(view.edge_blocker((x - 1, FRONT_ROW), (x, FRONT_ROW)), None, "the walk along the wall at {x}");
		}
	}
	for x in POST_SQUARES {
		assert!(!view.square_blocked((x, FRONT_ROW)), "the porch post at {x} carries no collision flag");
	}
}

fn flat_front() -> FlatWorld {
	let catalog = flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("wall_n_0", &["collideN", "cutN"], &["WallN"]),
		("window_n_0", &["transparentN"], &["WindowN"]),
		("shutter_n_0", &["attachedN"], &["WallOverlay"]),
		("post_0", &[], &["BlocksPlacement"]),
	]);
	let wall_with_window = [
		FlatObject::plain("floor_0"),
		FlatObject::plain("wall_n_0"),
		FlatObject::of_kind("window_n_0", ObjectKind::Window),
		FlatObject::plain("shutter_n_0"),
	];
	let wall_with_shutter_and_post = [
		FlatObject::plain("floor_0"),
		FlatObject::plain("wall_n_0"),
		FlatObject::plain("shutter_n_0"),
		FlatObject::plain("post_0"),
	];
	FlatWorld::new(catalog)
		.with_square((0, 0, 0), &[FlatObject::plain("floor_0")])
		.with_square((1, 0, 0), &[FlatObject::plain("floor_0")])
		.with_square((2, 0, 0), &[FlatObject::plain("floor_0")])
		.with_square((0, 1, 0), &wall_with_shutter_and_post)
		.with_square((1, 1, 0), &wall_with_window)
		.with_square((2, 1, 0), &wall_with_shutter_and_post)
}

#[test]
fn a_shutter_and_a_post_on_a_wall_square_change_nothing_about_the_wall() {
	let world = flat_front();
	let view = TerrainCollision::new(&world, 0);
	assert_eq!(view.edge_blocker((0, 1), (0, 0)), Some(Blocker::Wall));
	assert!(matches!(view.edge_blocker((1, 1), (1, 0)), Some(Blocker::Wall | Blocker::Window)));
	assert_eq!(view.edge_blocker((2, 0), (2, 1)), Some(Blocker::Wall));
}

#[test]
fn a_post_with_only_the_placement_flag_does_not_stop_the_walk_along_the_wall() {
	let world = flat_front();
	let view = TerrainCollision::new(&world, 0);
	assert!(!view.square_blocked((0, 1)));
	assert_eq!(view.edge_blocker((0, 1), (1, 1)), None);
	assert_eq!(view.edge_blocker((1, 1), (2, 1)), None);
}
