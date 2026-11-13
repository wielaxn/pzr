//! Which tile facts decide that a square cannot be walked into: the oracle's collision matrix (golden `player_collide_matrix`, the stock's
//! `isFree` of each square next to each square of two 22 x 22 areas) joined to the real map's objects of those squares.
//!
//! The collision is the stock's walking test, and that differs from `isFree` in one case (spec `sim/object-collision.md`, OB2): a
//! see-through solid square (`solidtrans`, no `solid`) with a low fence or a window on it or beside it is refused by `isFree` and
//! walked into. Those squares are counted apart and must all be of that kind.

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
	let (mut compared, mut differ, mut see_through_exceptions) = (0usize, Vec::new(), 0usize);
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
			if is_see_through_solid_only(&map, target) && stock_not_free {
				see_through_exceptions += 1;
			} else {
				differ.push((target, stock_not_free));
			}
		}
	}
	println!(
		"{compared} squares of the matrix compared with the stock's isFree, {} differ: {differ:?}, {see_through_exceptions} walked into under OB2",
		differ.len()
	);
	assert!(compared > 800);
	assert!(see_through_exceptions > 0);
	assert!(differ.is_empty(), "{differ:?}");
}

/// Whether some object of the square is `solidtrans` and none is `solid`.
fn is_see_through_solid_only(
	map: &dyn WorldView,
	at: (i32, i32),
) -> bool {
	let Some(square) = map.square(SquarePos::new(at.0, at.1, 0)) else {
		return false;
	};
	let facts: Vec<_> =
		square.objects().map(|object| map.tiles().walk_facts(object.sprite())).collect();
	facts.iter().any(|f| f.solid_trans) && !facts.iter().any(|f| f.solid)
}
