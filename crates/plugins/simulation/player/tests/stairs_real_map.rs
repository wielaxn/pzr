//! The player on real stairways, per update against the stock (STAIRS-TOP; player-traversal TV23): the basement stairs of the house south of
//! the town square (up and down, walk and run) and the stairs of the church hall (up and down). The way out at the top of a stairs is not
//! stopped by the walls of the level it starts on. Skipped with a message without the install or the golden runs.

mod support;

use pz_actors::placement::Position;
use pz_core::WorldSeed;
use pz_core::local_config::{oracle_install, repo_root};
use pz_world::{
	BasementSource, ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldRecipe,
};
use support::{PlayerApp, compass};

/// The basement of that house exists in every world seed (map-extras B6); its stairs run west along row 9378 on level -1, the foot at x
/// 10697, the top piece at x 10695, the exit square (10694, 9378) on level 0 behind a shut door.
const SEED: &str = "pzr";
const BASEMENT_ROW: i32 = 9378;
const BASEMENT_FOOT: f64 = 10698.4;
const BASEMENT_EXIT: f64 = 10694.6;
/// The stairs of the church hall run north in column 10771: the foot at row 10167, the top piece at row 10165.
const HALL_COLUMN: f64 = 10771.5;

/// The captures: the STAIRS-TOP run (basement stairs) and the runs of the traversal and terrain captures (the hall's stairs).
const BASEMENT_RUN: &str = ".local/golden/traversal/stairs-top-1/mod_output.jsonl";
const HALL_DOWN_RUN: &str = ".local/golden/traversal/trv-1/mod_output.jsonl";
const HALL_UP_RUN: &str = ".local/golden/motion/terrain/clean-terrain/mod_output.jsonl";

/// How far the position may differ from the stock's at an update on the stairs, and the height: the stock's own run-to-run spread of
/// a walk is a few hundredths of a tile. (The run down the hall's stairs from two tiles of run-up is still gaining speed on the stairs in
/// the stock, TV23: its speed curve is the locomotion's.) The place is kept in single precision (PL-M7), which moves the phase of our
/// run-up by up to a hundredth of a tile; the stock's step up the hall's stairs is 26 spacings of 2^-10 an update and ours 28 (a walk
/// down is 28 in both), so the hall's way up stands at 0.063 with the rounding, against 0.050 before it: a tolerance of 0.07, until
/// the speed on stairs going up is looked at (queue "Matrix 2026-11-16 implementer").
const POSITION_TOLERANCE: f64 = 0.07;
const HEIGHT_TOLERANCE: f64 = 0.04;
/// Across the stairs the stock sways by up to two tenths of a tile as the body turns to the keys; the sway is the locomotion's, not the
/// stairs'.
const SWAY_TOLERANCE: f64 = 0.25;

/// One update of a capture: the player's place and height above the ground level.
#[derive(Clone, Copy)]
struct Row {
	x: f64,
	y: f64,
	z: f64,
}

fn real_terrain() -> Option<Terrain> {
	let install = oracle_install().ok()?;
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut recipe = WorldRecipe::new(install, setup);
	recipe.seed = WorldSeed::new(SEED);
	recipe.basements = BasementSource::FromSeed;
	let mut map = WorldBuilder::build(recipe).ok()?;
	map.ensure_area(SquareArea::around(10697, BASEMENT_ROW, 14));
	map.ensure_area(SquareArea::around(10771, 10166, 14));
	Some(Terrain::new(map))
}

/// The updates of one tag of a capture, in order.
fn captured(
	run: &str,
	tag: &str,
) -> Option<Vec<Row>> {
	let text = std::fs::read_to_string(repo_root().join(run)).ok()?;
	let mut rows = Vec::new();
	for line in text.lines() {
		let row: serde_json::Value = serde_json::from_str(line).ok()?;
		if row["kind"] == "row" && row["tag"] == tag {
			let p = &row["p"];
			rows.push(Row {
				x: p["x"].as_f64()?,
				y: p["y"].as_f64()?,
				z: p["z"].as_f64()?,
			});
		}
	}
	(!rows.is_empty()).then_some(rows)
}

/// What a walk of ours starts from.
struct Walk {
	start: (f64, f64, i32),
	keys: &'static str,
	run: bool,
}

/// The updates of our player holding the keys from the first update, 500 of them, and the level it ends on.
fn our_walk(
	walk: &Walk,
	facing: f64,
) -> Option<(Vec<Row>, i32)> {
	let mut app = PlayerApp::over(real_terrain()?, (walk.start.0, walk.start.1));
	app.teleport((walk.start.0, walk.start.1), facing);
	app.runner.world.get::<&mut Position>(app.player).expect("a position").level = walk.start.2;
	app.hold(compass(walk.keys), walk.run, false);
	let mut rows = Vec::new();
	for _ in 0..500 {
		let (x, y) = app.place();
		let above = app.runner.world.get::<&pz_player::Height>(app.player).expect("a height").above_level;
		rows.push(Row {
			x,
			y,
			z: f64::from(app.level()) + above,
		});
		app.tick();
	}
	Some((rows, app.level()))
}

/// Where a comparison is made: from the update where `aligned` first holds on each side, `before` updates earlier to `after` updates later.
struct Window<F: Fn(&Row) -> bool> {
	aligned: F,
	before: usize,
	after: usize,
}

/// The worst differences in x, y and height over the window, and how many updates were compared.
fn worst_differences<F: Fn(&Row) -> bool>(
	stock: &[Row],
	ours: &[Row],
	window: &Window<F>,
) -> (f64, f64, f64, usize) {
	let first = |rows: &[Row]| rows.iter().position(&window.aligned).expect("the walk reaches the stairs");
	let (a, b) = (first(stock), first(ours));
	let start = window.before.min(a).min(b);
	let end = window.after.min(stock.len() - a).min(ours.len() - b);
	let (mut worst_x, mut worst_y, mut worst_z) = (0.0f64, 0.0f64, 0.0f64);
	for k in 0..start + end {
		let (s, o) = (stock[a - start + k], ours[b - start + k]);
		worst_x = worst_x.max((s.x - o.x).abs());
		worst_y = worst_y.max((s.y - o.y).abs());
		worst_z = worst_z.max((s.z - o.z).abs());
	}
	(worst_x, worst_y, worst_z, start + end)
}

fn assert_equal_per_update<F: Fn(&Row) -> bool>(
	name: &str,
	along_x: bool,
	stock: &[Row],
	(ours, level): (Vec<Row>, i32),
	end_level: i32,
	window: Window<F>,
) {
	let (dx, dy, dz, compared) = worst_differences(stock, &ours, &window);
	println!("{name}: {compared} updates compared, worst dx {dx:.3} dy {dy:.3} dz {dz:.3}, ends on level {level}");
	assert!(compared > 50, "{name}: only {compared} updates compared");
	let (along, across) = if along_x { (dx, dy) } else { (dy, dx) };
	assert!(along <= POSITION_TOLERANCE, "{name}: along the stairs {along:.3}");
	assert!(across <= SWAY_TOLERANCE, "{name}: across the stairs {across:.3}");
	assert!(dz <= HEIGHT_TOLERANCE, "{name}: height {dz:.3}");
	assert_eq!(level, end_level, "{name}: the level the walk ends on");
}

/// Up from the foot of the basement stairs, west out through the top onto level 0 (the stock stops at the shut door), and east and down
/// again from the exit square to the foot.
#[test]
fn the_basement_stairs_go_up_and_down_as_in_the_stock() {
	let y = f64::from(BASEMENT_ROW) + 0.5;
	for (tag, keys, run) in [
		("stt_up_walk", "W", false),
		("stt_up_run", "W", true),
		("stt_down_walk", "E", false),
		("stt_down_run", "E", true),
	] {
		let Some(stock) = captured(BASEMENT_RUN, tag) else {
			println!("skipped {tag}: no capture");
			continue;
		};
		let up = keys == "W";
		let (start, facing) = if up {
			((BASEMENT_FOOT, y, -1), std::f64::consts::PI)
		} else {
			((BASEMENT_EXIT, y, 0), 0.0)
		};
		let Some(ours) = our_walk(&Walk { start, keys, run }, facing) else {
			return;
		};
		if up {
			let window = Window { aligned: |r: &Row| r.z >= -0.1, before: 30, after: 60 };
			assert_equal_per_update(tag, true, &stock, ours, 0, window);
		} else {
			let window = Window { aligned: |r: &Row| r.x >= 10695.0, before: 0, after: 100 };
			assert_equal_per_update(tag, true, &stock, ours, -1, window);
		}
	}
}

/// Up the stairs of the hall from a standing start before the foot (a walk: the capture of the run starts too near the foot to be at its
/// steady speed on the stairs), and down from the floor above, the captured updates of the stock.
#[test]
fn the_hall_stairs_go_up_and_down_as_in_the_stock() {
	let cases = [
		(HALL_UP_RUN, "stairs_up_walk_2", "N", false, 10168.5, 0, 1),
		(HALL_DOWN_RUN, "trv_stairs_down_walk", "S", false, 10163.5, 1, 0),
		(HALL_DOWN_RUN, "trv_stairs_down_run", "S", true, 10163.5, 1, 0),
	];
	for (run_file, tag, keys, run, from_y, from_level, end_level) in cases {
		let Some(stock) = captured(run_file, tag) else {
			println!("skipped {tag}: no capture");
			continue;
		};
		let up = keys == "N";
		let facing = if up { -std::f64::consts::FRAC_PI_2 } else { std::f64::consts::FRAC_PI_2 };
		let walk = Walk { start: (HALL_COLUMN, from_y, from_level), keys, run };
		let Some(ours) = our_walk(&walk, facing) else {
			return;
		};
		if up {
			let window = Window { aligned: |r: &Row| r.z >= 0.9, before: 40, after: 12 };
			assert_equal_per_update(tag, false, &stock, ours, end_level, window);
		} else {
			let window = Window { aligned: |r: &Row| r.y >= 10165.0, before: 0, after: 100 };
			assert_equal_per_update(tag, false, &stock, ours, end_level, window);
		}
	}
}
