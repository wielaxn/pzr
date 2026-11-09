//! Which tile facts decide that a square cannot be walked into: the oracle's collision matrix (golden `player_collide_matrix`, the stock's
//! `isFree` of each square next to each square of two 22 x 22 areas) joined to the real map's objects of those squares.

use pz_collision::CollisionView;
use pz_core::local_config::{oracle_install, repo_root};
use pz_world::{
	ErosionSetup, SquareArea, SquarePos, WorldBuilder, WorldLoad, WorldRecipe, WorldView,
};
use serde_json::Value;

#[test]
fn the_squares_the_collision_refuses_are_the_ones_the_stock_calls_not_free() {
	let Ok(install) = oracle_install() else {
		println!("SKIP: no install");
		return;
	};
	let dir = repo_root().join(".local/golden/sim/player_collide_matrix");
	let Some(run) =
		std::fs::read_dir(&dir).ok().and_then(|r| r.filter_map(Result::ok).map(|e| e.path()).max())
	else {
		println!("SKIP: no golden");
		return;
	};
	let rows: Vec<Value> = std::fs::read_to_string(run.join("out.jsonl"))
		.unwrap()
		.lines()
		.filter(|l| l.contains("\"coll\""))
		.map(|l| serde_json::from_str(l).unwrap())
		.collect();
	let (mut lo, mut hi) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
	for r in &rows {
		let (x, y) = (r["x"].as_i64().unwrap() as i32, r["y"].as_i64().unwrap() as i32);
		lo = (lo.0.min(x - 2), lo.1.min(y - 2));
		hi = (hi.0.max(x + 3), hi.1.max(y + 3));
	}
	println!("matrix area {lo:?} {hi:?}");
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut map = WorldBuilder::build(WorldRecipe::new(&install, setup)).expect("the world");
	map.ensure_area(SquareArea::new(lo, hi));
	// per target square: the stock's isFree against our rule
	let view = pz_collision::TerrainCollision::new(&map, 0);
	let (mut compared, mut differ) = (0usize, Vec::new());
	let mut seen = std::collections::BTreeSet::new();
	for r in &rows {
		if !(r["dx"] == 0 || r["dy"] == 0) {
			continue;
		}
		let target = (
			r["x"].as_i64().unwrap() as i32 + r["dx"].as_i64().unwrap() as i32,
			r["y"].as_i64().unwrap() as i32 + r["dy"].as_i64().unwrap() as i32,
		);
		if !seen.insert(target) || map.square(SquarePos::new(target.0, target.1, 0)).is_none() {
			continue;
		}
		compared += 1;
		let stock_not_free = r["freeC"].as_i64() != Some(1);
		if view.square_blocked(target) != stock_not_free {
			differ.push((target, stock_not_free));
		}
	}
	println!(
		"{compared} squares of the matrix compared with the stock's isFree, {} differ: {differ:?}",
		differ.len()
	);
	assert!(compared > 800);
	assert!(differ.is_empty(), "{differ:?}");
}
