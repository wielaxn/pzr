//! The played player on sand: the walk and run variables of an update follow the square its place was on at the end of the previous
//! update, a step and not a ramp (PL-B5, PL-B6).

mod support;

use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog_with_values};
use support::{PlayerApp, compass};

/// The squares from this column on are sand.
const FIRST_SAND_COLUMN: i32 = 12;
const SIDE: i32 = 30;
const START: (f64, f64) = (8.5, 5.5);
/// The sand takes 0.05 off the walk variable, 0.8 on grass (PL-V1).
const SAND_LOSS: f64 = 0.05;
const GRASS_WALK: f64 = 0.8;

fn beach() -> FlatWorld {
	let tiles = flat_catalog_with_values(&[
		("blends_natural_01_5", &["solidfloor"], &[("FloorMaterial", "Sand")]),
		("blends_natural_01_22", &["solidfloor"], &[("FloorMaterial", "Grass_Dark")]),
	]);
	let mut world = FlatWorld::new(tiles);
	for y in 0..SIDE {
		for x in 0..SIDE {
			let tile = if x >= FIRST_SAND_COLUMN { "blends_natural_01_5" } else { "blends_natural_01_22" };
			world = world.with_square((x, y, 0), &[FlatObject::plain(tile)]);
		}
	}
	world
}

/// The walk variable of each update and the place that update left, for a walk east over the border.
fn walk_east() -> Vec<(f64, f64)> {
	let mut app = PlayerApp::new(beach(), START);
	app.hold(compass("E"), false, false);
	(0..120)
		.map(|_| {
			app.tick();
			(app.variables().0, app.place().0)
		})
		.collect()
}

#[test]
fn the_variable_drops_one_update_after_the_place_enters_the_sand() {
	if !PlayerApp::new(beach(), START).shod {
		println!("skipped: no install, so no shoes, so no neutral variables");
		return;
	}
	let updates = walk_east();
	let mut place_before = START.0;
	let mut entered = None;
	for (update, &(variable, place)) in updates.iter().enumerate() {
		let on_sand_before = place_before.floor() as i32 >= FIRST_SAND_COLUMN;
		let expected = if on_sand_before { GRASS_WALK - SAND_LOSS } else { GRASS_WALK };
		assert!((variable - expected).abs() < 1e-5, "update {update}: variable {variable}, expected {expected}");
		if on_sand_before && entered.is_none() {
			entered = Some(update);
			let entering_update_variable = updates[update - 1].0;
			assert!((entering_update_variable - GRASS_WALK).abs() < 1e-5, "the update the place enters the sand still reads grass");
		}
		place_before = place;
	}
	assert!(entered.is_some(), "the walk reaches the sand");
}
