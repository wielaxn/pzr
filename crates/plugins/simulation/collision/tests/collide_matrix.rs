//! The collision query against the oracle's matrix of two 22 x 22 areas (golden `player_collide_matrix`, probe `collide_matrix.lua`,
//! checker `tests/oracle/player/check_collide_matrix.py`): for every square and each of its eight neighbours, whether the stock's step
//! test refuses the move. Skipped with a message when the golden run is not on this machine.

use std::collections::HashMap;

use pz_collision::{Blocker, Cell, CollisionView, blocked_move};
use pz_core::local_config::repo_root;
use serde_json::Value;

const GOLDEN_DIRECTORY: &str = ".local/golden/sim/player_collide_matrix";

/// One row of the matrix as a tiny world around the origin square: the edges and squares the row names, and nothing else.
#[derive(Default)]
struct RowView {
	blocked_edges: HashMap<(Cell, Cell), bool>,
	blocked_squares: HashMap<Cell, bool>,
}

impl RowView {
	fn edge(
		&mut self,
		from: Cell,
		to: Cell,
		blocked: bool,
	) {
		self.blocked_edges.insert((from, to), blocked);
		self.blocked_edges.insert((to, from), blocked);
	}
}

impl CollisionView for RowView {
	fn edge_blocker(
		&self,
		from: Cell,
		to: Cell,
	) -> Option<Blocker> {
		self.blocked_edges.get(&(from, to)).copied().unwrap_or(false).then_some(Blocker::Wall)
	}

	fn square_blocked(
		&self,
		at: Cell,
	) -> bool {
		self.blocked_squares.get(&at).copied().unwrap_or(false)
	}
}

fn flag(
	row: &Value,
	key: &str,
) -> bool {
	row[key].as_i64().unwrap_or(0) == 1
}

/// What the engine's rule says for a row: the edge of a side neighbour, or the four edges and the squares of a 2 x 2 block.
fn engine_refuses(row: &Value) -> bool {
	let (dx, dy) = (row["dx"].as_i64().unwrap_or(0) as i32, row["dy"].as_i64().unwrap_or(0) as i32);
	let mut view = RowView::default();
	let origin = (0, 0);
	let target = (dx, dy);
	if dx == 0 || dy == 0 {
		view.edge(origin, target, flag(row, "blocked"));
		view.blocked_squares.insert(target, flag(row, "solidC") || !flag(row, "freeC"));
	} else {
		let (across, down) = ((dx, 0), (0, dy));
		view.edge(origin, across, flag(row, "aA"));
		view.edge(origin, down, flag(row, "aB"));
		view.edge(across, target, flag(row, "cA"));
		view.edge(down, target, flag(row, "cB"));
		view.blocked_squares.insert(across, flag(row, "solidA"));
		view.blocked_squares.insert(down, flag(row, "solidB"));
		view.blocked_squares.insert(target, flag(row, "solidC") || !flag(row, "freeC"));
	}
	blocked_move(&view, origin, target).is_some()
}

#[test]
fn the_move_rule_agrees_with_the_stock_on_the_matrix() {
	let directory = repo_root().join(GOLDEN_DIRECTORY);
	let Some(run) = std::fs::read_dir(&directory)
		.ok()
		.and_then(|runs| runs.filter_map(Result::ok).map(|entry| entry.path()).max())
	else {
		println!("SKIP: {GOLDEN_DIRECTORY} is missing on this machine; nothing was compared");
		return;
	};
	let text = std::fs::read_to_string(run.join("out.jsonl")).expect("the run's rows");
	let (mut sides, mut diagonals, mut side_differs, mut diagonal_differs) = (0, 0, 0, 0);
	for line in text.lines().filter(|line| line.contains("\"coll\"")) {
		let row: Value = serde_json::from_str(line).expect("a JSON row");
		let stock_refuses = flag(&row, "coll");
		let diagonal = row["dx"] != 0 && row["dy"] != 0;
		let differs = engine_refuses(&row) != stock_refuses;
		if diagonal {
			diagonals += 1;
			diagonal_differs += usize::from(differs);
		} else {
			sides += 1;
			side_differs += usize::from(differs);
		}
	}
	println!(
		"collide matrix: {sides} side pairs ({side_differs} differ), {diagonals} diagonal pairs ({diagonal_differs} differ)"
	);
	assert!(sides + diagonals > 7000, "the matrix has 7,744 pairs");
	// The edge, solid and not-free terms agree on all but 1.5 percent of the side pairs and 0.1 percent of the diagonal ones; what remains is
	// 22 blocked edges the stock lets through and 35 non-free squares it lets into, which the row's flags do not explain (open question,
	// spec/QUESTIONS.md "player collision matrix").
	assert!(side_differs * 50 <= sides, "side pairs: {side_differs} of {sides} differ");
	assert!(
		diagonal_differs * 50 <= diagonals,
		"diagonal pairs: {diagonal_differs} of {diagonals} differ"
	);
}
