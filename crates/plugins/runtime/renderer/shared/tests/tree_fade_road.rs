//! The road walk (render.tree.flicker.001): the stock's per-frame numbers of the natural trees along a road while the player is put on a path
//! beside them (`tests/oracle/render/treefade/tf_trace_road.lua`, kept under `.local/motion/tfroad-*`), replayed through the fade rules: the
//! character's place and the frame multiplier of every frame go in; whether each tree is drawn, flagged and cut, and so its fade and crown value,
//! must come out as the stock's. The trace is game material and is not in the repository: without it the test does nothing.

use std::path::PathBuf;

use pz_core::local_config::repo_root;
use pz_render_shared::world::trees::env::is_drawn_in_window;
use pz_render_shared::world::trees::fade::{
	COVERING_TARGET, Character, RoomFacts, TreeClock, TreeFadeStates, TreeValues, is_cut,
	is_flagged, is_tall,
};

const WINDOW_HALF: (f32, f32) = (640.0, 360.0);
const FEET_BELOW_MIDDLE: f32 = 56.0;
const TOLERANCE: f32 = 1e-4;

fn newest_trace() -> Option<PathBuf> {
	let mut runs: Vec<_> = std::fs::read_dir(repo_root().join(".local/motion"))
		.ok()?
		.flatten()
		.filter(|e| e.file_name().to_string_lossy().starts_with("tfroad-"))
		.map(|e| e.path().join("mod_output.jsonl"))
		.filter(|p| p.exists())
		.collect();
	runs.sort();
	runs.pop()
}

struct Tree {
	name: String,
	square: (i32, i32, i32),
	tall: bool,
}

#[test]
fn the_trees_along_a_road_walk_are_in_the_stocks_state_at_every_frame() {
	let Some(path) = newest_trace() else {
		eprintln!("no tfroad trace under .local/motion: nothing to replay");
		return;
	};
	let text = std::fs::read_to_string(path).expect("the trace is readable");
	let rows: Vec<serde_json::Value> = text
		.lines()
		.filter(|l| l.starts_with('{'))
		.map(|l| serde_json::from_str(l).expect("a JSON line"))
		.collect();
	let list = rows.iter().find(|r| r["ev"] == "natural_trees").expect("the trace lists the trees");
	let trees: Vec<Tree> = list["list"]
		.as_array()
		.expect("a list")
		.iter()
		.map(|t| Tree {
			name: t["name"].as_str().unwrap().to_owned(),
			square: (t["x"].as_i64().unwrap() as i32, t["y"].as_i64().unwrap() as i32, 0),
			tall: is_tall(t["sprite"].as_str().unwrap_or("")),
		})
		.collect();
	let mut states = TreeFadeStates::default();
	let (mut checked, mut drawn_frames, mut tall_cuts) = (0, 0, 0);
	let mut mismatches = Vec::new();
	// the trace begins part way through the trees' lives: each starts from the numbers of its first row
	if let Some(first) = rows.iter().find(|r| r["kind"] == "tf") {
		for (index, tree) in trees.iter().enumerate() {
			let stock = &first["rows"][index];
			states.start_from(
				(tree.square.0, tree.square.1, 0, 0),
				TreeValues {
					fade: stock[1].as_f64().unwrap() as f32,
					crown: stock[2].as_f64().unwrap() as f32,
				},
			);
		}
	}
	for row in rows.iter().filter(|r| r["kind"] == "tf") {
		let (px, py) = (row["px"].as_f64().unwrap(), row["py"].as_f64().unwrap());
		let character = Character {
			x: px,
			y: py,
			level: 0,
			aiming: false,
			in_vehicle: false,
		};
		let rooms = RoomFacts {
			own_room: None,
			room_near: row["rooms"].as_f64().unwrap_or(0.0) > 0.0,
		};
		let clock = TreeClock {
			frame: row["rf"].as_u64().unwrap(),
			multiplier: row["tf"].as_f64().unwrap() as f32,
		};
		for (index, tree) in trees.iter().enumerate() {
			let stock = &row["rows"][index];
			assert_eq!(stock[0], tree.name.as_str());
			let (x, y) = (tree.square.0 as f32, tree.square.1 as f32);
			let across = 64.0 * ((x - y) - (px - py) as f32);
			let down = 32.0 * ((x + y) - (px + py) as f32) + 32.0 + FEET_BELOW_MIDDLE;
			if !is_drawn_in_window((tree.square.0, tree.square.1), (across, down), WINDOW_HALF) {
				continue;
			}
			drawn_frames += 1;
			let flagged = is_flagged(tree.square, &character);
			let cut = tree.tall && is_cut(tree.square, &character, &rooms);
			tall_cuts += usize::from(cut);
			let on_the_square = tree.tall
				&& (px.floor() as i32, py.floor() as i32) == (tree.square.0, tree.square.1);
			let target = if on_the_square {
				COVERING_TARGET
			} else {
				1.0
			};
			let values = states.values_of(
				(tree.square.0, tree.square.1, 0, 0),
				(flagged, cut),
				target,
				Some((clock, false)),
			);
			let (fade, crown) =
				(stock[1].as_f64().unwrap() as f32, stock[2].as_f64().unwrap() as f32);
			if (values.fade - fade).abs() > TOLERANCE || (values.crown - crown).abs() > TOLERANCE {
				mismatches.push(format!(
					"{} frame {}: ours fade {} crown {}, stock fade {fade} crown {crown}",
					tree.name, clock.frame, values.fade, values.crown
				));
			}
			checked += 1;
		}
	}
	eprintln!(
		"{} trees, {checked} tree frames drawn of {drawn_frames}, {tall_cuts} cut frames, {} mismatches",
		trees.len(),
		mismatches.len()
	);
	assert!(mismatches.is_empty(), "{} of {checked}: first: {}", mismatches.len(), mismatches[0]);
}
