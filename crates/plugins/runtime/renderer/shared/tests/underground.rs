//! A player below the ground sees nothing above his level (spec `spec/render/cutaway.md` C29); a player on or above it sees the levels above as
//! before (`LevelPlan`).

use std::path::Path;

use pz_render_shared::world::{RenderTables, RenderWorld, plan_levels};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};

const TOP_LEVEL: i32 = 16;

fn world() -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[("floor_0", &["solidfloor"], &[])]));
	for level in -1..=2 {
		world = world.with_square((5, 5, level), &[FlatObject::plain("floor_0")]);
	}
	world
}

fn draws(
	level_of_player: i32,
	level: i32,
) -> bool {
	let world = world();
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(&world, &tables);
	plan_levels(&render_world, 5, 5, level_of_player).draws(&render_world, 5, 5, level)
}

#[test]
fn a_player_in_a_basement_sees_his_own_level_alone() {
	assert!(draws(-1, -1));
	for level in 0..=2 {
		assert!(!draws(-1, level), "level {level} is above the basement");
	}
}

#[test]
fn a_player_on_the_ground_still_sees_the_levels_above_when_no_building_is_collapsed() {
	assert!(draws(0, 0) && draws(0, 1) && draws(0, 2));
	assert!(draws(1, 0) && draws(1, 1));
}

#[test]
fn the_highest_level_drawn_is_the_basement_itself_underground_and_the_top_otherwise() {
	let world = world();
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(&world, &tables);
	assert_eq!(plan_levels(&render_world, 5, 5, -1).highest_level_drawn(TOP_LEVEL), -1);
	assert_eq!(plan_levels(&render_world, 5, 5, 0).highest_level_drawn(TOP_LEVEL), TOP_LEVEL);
	assert_eq!(plan_levels(&render_world, 5, 5, 3).highest_level_drawn(TOP_LEVEL), TOP_LEVEL);
}
