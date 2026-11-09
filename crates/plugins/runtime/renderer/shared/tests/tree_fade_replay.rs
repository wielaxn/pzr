//! Replays the stock's own per-frame tree numbers (the trace of `tests/oracle/render/treefade/tf_trace.lua`, run through
//! `tools/oracle/client_motion.py`, kept under `.local/motion/tf-*`) through the fade rules: the character's place and the frame multiplier of
//! every frame go in, and the fade and crown value of every tree must come out as the stock's (spec tree-fade.md TF3, TF8 to TF11). The trace is
//! game material and is not in the repository: without it the test does nothing.

use std::path::PathBuf;

use pz_core::local_config::repo_root;
use pz_render_shared::world::trees::fade::{
	COVERING_TARGET, Character, RoomFacts, TreeClock, TreeFadeStates, is_cut, is_flagged,
};

/// The tests of the first trace: the trees `mk` makes in sections A and the tags of sections A to C that keep the same five trees.
const TAGS: [&str; 9] = [
	"A_new",
	"B_leave",
	"B_return",
	"C_speed2_leave",
	"C_speed2_return",
	"C_speed3_leave",
	"C_speed3_return",
	"C_speed4_leave",
	"C_speed4_return",
];
const TOLERANCE: f32 = 1e-5;

/// The five trees of section A: name, offset from the square the character starts on, tall.
const TREES: [(&str, (i32, i32), bool); 5] = [
	("ord_p4p4", (4, 4), false),
	("ord_m4m4", (-4, -4), false),
	("ord_p4m4", (4, -4), false),
	("xl_p6p6", (6, 6), true),
	("xxl_p7p3", (7, 3), true),
];

fn newest_trace() -> Option<PathBuf> {
	let motion = repo_root().join(".local/motion");
	let mut runs: Vec<_> = std::fs::read_dir(motion)
		.ok()?
		.flatten()
		.filter(|e| e.file_name().to_string_lossy().starts_with("tf-"))
		.map(|e| e.path().join("mod_output.jsonl"))
		.filter(|p| p.exists())
		.collect();
	runs.sort();
	runs.pop()
}

#[test]
fn the_fade_and_crown_values_of_the_stock_trace_are_reproduced_frame_by_frame() {
	let Some(path) = newest_trace() else {
		eprintln!("no tf trace under .local/motion: nothing to replay");
		return;
	};
	let text = std::fs::read_to_string(path).expect("the trace is readable");
	let mut states = TreeFadeStates::default();
	let mut origin: Option<(i32, i32)> = None;
	let mut checked = 0;
	for line in text.lines().filter(|l| l.starts_with('{')) {
		let row: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
		if row["kind"] != "tf" || !TAGS.contains(&row["tag"].as_str().unwrap_or("")) {
			continue;
		}
		let (px, py) = (row["px"].as_f64().unwrap(), row["py"].as_f64().unwrap());
		let (ox, oy) = *origin.get_or_insert((px.floor() as i32, py.floor() as i32));
		let character = Character {
			x: px,
			y: py,
			level: 0,
			aiming: false,
			in_vehicle: false,
		};
		let clock = TreeClock {
			frame: row["rf"].as_u64().unwrap(),
			multiplier: row["tf"].as_f64().unwrap() as f32,
		};
		for (index, (name, (dx, dy), tall)) in TREES.iter().enumerate() {
			let square = (ox + dx, oy + dy, 0);
			let flagged = is_flagged(square, &character);
			let cut = *tall && is_cut(square, &character, &RoomFacts::NONE);
			let on_the_square = *tall
				&& (character.x.floor() as i32, character.y.floor() as i32) == (square.0, square.1);
			let target = if on_the_square {
				COVERING_TARGET
			} else {
				1.0
			};
			let values = states.values_of(
				(square.0, square.1, 0, 0),
				(flagged, cut),
				target,
				Some((clock, false)),
			);
			let stock = &row["rows"][index];
			assert_eq!(stock[0], *name);
			let (fade, crown) =
				(stock[1].as_f64().unwrap() as f32, stock[2].as_f64().unwrap() as f32);
			assert!(
				(values.fade - fade).abs() < TOLERANCE && (values.crown - crown).abs() < TOLERANCE,
				"{} frame {} of {}: ours fade {} crown {}, stock fade {fade} crown {crown}",
				name,
				clock.frame,
				row["tag"],
				values.fade,
				values.crown
			);
			assert_eq!(
				u8::from(flagged),
				stock[3].as_u64().unwrap() as u8,
				"flag of {name} in frame {}",
				clock.frame
			);
			checked += 1;
		}
	}
	assert!(checked > 0, "the trace holds none of the replayed tags");
}
