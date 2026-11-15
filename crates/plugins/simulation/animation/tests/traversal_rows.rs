//! Writes the player's stairs walks and falls as per-update rows in the format of the stock capture (`tests/oracle/traversal/traversal_client.lua`),
//! for `python3 tests/oracle/traversal/check_paths.py --client FILE --stairs --falls`. Ignored: it runs only when asked, with the file's path
//! in `PZR_TRAVERSAL_ROWS`:
//!
//!     PZR_TRAVERSAL_ROWS=/tmp/ours.jsonl cargo test --release -p pz-animation --test traversal_rows -- --ignored

mod support;

use std::io::Write;

use pz_actors::placement::Position;
use support::player_game::Game;
use support::traversal::{
	BOTTOM_ROW, COLUMN, TOP_ROW, flat_floor, game_over, height, place, release_at, stairwell, state,
};

const FACING_SOUTH: f64 = std::f64::consts::FRAC_PI_2;
const FACING_NORTH: f64 = -std::f64::consts::FRAC_PI_2;

fn row(
	file: &mut std::fs::File,
	tag: &str,
	game: &Game,
) {
	let position = *game.runner.world.get::<&Position>(game.player).expect("position");
	let line = serde_json::json!({
		"kind": "row",
		"tag": tag,
		"p": { "x": position.x, "y": position.y, "z": height(game), "st": state(game), "an": state(game) },
	});
	writeln!(file, "{line}").expect("the rows file is written");
}

fn gait_name(
	run: bool,
	sprint: bool,
) -> &'static str {
	match (run, sprint) {
		(_, true) => "sprint",
		(true, false) => "run",
		_ => "walk",
	}
}

/// Down the stairs from the level above, from 1.5 squares behind the opening, and up from half a square before the foot.
fn stairs(file: &mut std::fs::File) {
	for (run, sprint) in [(false, false), (true, false), (false, true)] {
		let Some(mut game) = game_over(stairwell()) else {
			return;
		};
		place(&mut game, (f64::from(COLUMN) + 0.5, f64::from(TOP_ROW) - 1.5, 1), FACING_SOUTH);
		game.keys("S", run, sprint);
		for _ in 0..400 {
			game.tick();
			row(file, &format!("trv_stairs_down_{}", gait_name(run, sprint)), &game);
		}
		let Some(mut game) = game_over(stairwell()) else {
			return;
		};
		place(&mut game, (f64::from(COLUMN) + 0.5, f64::from(BOTTOM_ROW) + 1.5, 0), FACING_NORTH);
		game.keys("N", run, sprint);
		for _ in 0..400 {
			game.tick();
			row(file, &format!("trv_stairs_up_{}", gait_name(run, sprint)), &game);
		}
	}
}

fn falls(file: &mut std::fs::File) {
	for height in [0.4, 0.6, 1.0, 1.6, 2.0, 2.6, 3.0] {
		let Some(mut game) = game_over(flat_floor()) else {
			return;
		};
		for _ in 0..5 {
			game.tick();
		}
		release_at(&mut game, height);
		for _ in 0..420 {
			game.tick();
			row(file, &format!("trv_fall_h{height:.1}"), &game);
		}
	}
}

#[test]
#[ignore]
fn write_the_rows() {
	let Ok(path) = std::env::var("PZR_TRAVERSAL_ROWS") else {
		println!("PZR_TRAVERSAL_ROWS names no file");
		return;
	};
	let mut file = std::fs::File::create(path).expect("the rows file");
	stairs(&mut file);
	falls(&mut file);
}
