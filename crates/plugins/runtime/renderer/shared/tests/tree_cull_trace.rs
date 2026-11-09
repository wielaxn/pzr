//! Which trees the stock draws (render.tree.cull.001): the stock's answers for one tree object at a time on the screen-horizontal and
//! screen-vertical lines of the player, still and with the aim pan held, against the margin rule (`tests/oracle/render/treefade/tf_trace_cull2.lua`,
//! kept under `.local/motion/tfcull*-*`). The trace is game material and is not in the repository: without it the test does nothing.

use std::path::PathBuf;

use pz_core::local_config::repo_root;
use pz_render_shared::world::trees::env::is_drawn_in_window;

const WINDOW_HALF: (f32, f32) = (640.0, 360.0);
const FEET_BELOW_MIDDLE: f64 = 56.0;
/// The trace's camera offsets at the first still place: the offsets of other places and of a pan are read against them.
const BASE_PLACE: (f64, f64) = (10628.5, 9278.5);
const BASE_OFFSETS: (f64, f64) = (85760.0, 636608.0);

fn newest_trace() -> Option<PathBuf> {
	let mut runs: Vec<_> = std::fs::read_dir(repo_root().join(".local/motion"))
		.ok()?
		.flatten()
		.filter(|e| e.file_name().to_string_lossy().starts_with("tfcull"))
		.map(|e| e.path().join("mod_output.jsonl"))
		.filter(|p| p.exists())
		.collect();
	runs.sort();
	runs.pop()
}

#[test]
fn the_margin_rule_matches_the_stocks_draw_decisions_to_the_side_and_the_pan() {
	let Some(path) = newest_trace() else {
		eprintln!("no tfcull trace under .local/motion: nothing to compare");
		return;
	};
	let text = std::fs::read_to_string(path).expect("the trace is readable");
	let (mut trees, mut mismatches, mut stock_only) = (0, 0, 0);
	for line in text.lines().filter(|l| l.starts_with('{')) {
		let row: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
		if row["kind"] != "cull2" {
			continue;
		}
		let cam = &row["cam"];
		let (px, py) = (cam["px"].as_f64().unwrap(), cam["py"].as_f64().unwrap());
		let pan_x = cam["offx"].as_f64().unwrap()
			- (BASE_OFFSETS.0 + 64.0 * ((px - py) - (BASE_PLACE.0 - BASE_PLACE.1)));
		let pan_y = cam["offy"].as_f64().unwrap()
			- (BASE_OFFSETS.1 + 32.0 * ((px + py) - (BASE_PLACE.0 + BASE_PLACE.1)));
		for tree in row["rows"].as_array().unwrap() {
			let (x, y) = (tree[1].as_f64().unwrap(), tree[2].as_f64().unwrap());
			let stock_drew = tree[3].as_f64().unwrap_or(0.0) > 0.0;
			let across = 64.0 * ((x - y) - (px - py)) - pan_x;
			let down = 32.0 * ((x + y) - (px + py)) + 32.0 + FEET_BELOW_MIDDLE - pan_y;
			let ours =
				is_drawn_in_window((x as i32, y as i32), (across as f32, down as f32), WINDOW_HALF);
			trees += 1;
			mismatches += usize::from(ours != stock_drew);
			stock_only += usize::from(stock_drew && !ours);
		}
	}
	eprintln!(
		"{trees} trees, {mismatches} mismatches, {stock_only} drawn by the stock and not by us"
	);
	assert_eq!(mismatches, 0, "of {trees} trees");
	assert!(stock_only == 0, "{stock_only} trees vanish that the stock draws");
}
