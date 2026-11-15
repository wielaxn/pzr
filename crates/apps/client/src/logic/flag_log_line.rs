//! The lines of the flag log (`--flag-log DIR`): one file `DIR/<scenario>.jsonl` for a script, in the shape of the stock's vision probe
//! (`tests/oracle/vision_smooth/vis_replay.lua`), so that `tools/parity/vision_smooth/analyse.py` and `compare.py` read it as they read the stock's.
//!
//! ```text
//! {"kind":"vsh","scn":"turn90_aim_r0","box":[10779,9086,10805,9106,0],"settle":150,"start":[10792.5,9096.5,0],"updates":340,"n":1,"n0":150,"frames":false,"zoom":1}
//! {"kind":"vs","scn":"turn90_aim_r0","n":151,"su":0,"ms":2517,"x":10792.5,"y":9096.5,"z":0,"lx":0.7071,"ly":-0.7071,"aim":true,
//!  "ox":107904,"oy":636032,"tx":107904,"ty":636032,"rx":0,"ry":0,"zoom":1,"tf":0.5,"box":"7uuff3aa..."}
//! ```
//!
//! `su` is the script update (0 is the first update after the settle; the settle's updates are not written). `box` is five characters for each square of
//! the box, row by row from the north-west corner: a hex digit of the flags (1 can-see, 2 could-see, 4 seen), the dark multiplier and its target each as a
//! letter from `a` in twentieths, and the light's red byte as two hex digits. Ours has the vision rules' own facts only: the multiplier and its target are
//! 1 for a seen square and 0 for an unseen one, and the light is 255 for a seen square and 0 for an unseen one (the renderer's light and the border
//! fractions of `vision-darkening.md` VD4 are not in the simulation). The camera is the one that follows the character exactly (a headless run has no pan).

use std::fmt::Write;

use serde_json::{Value, json};

use crate::types::flag_sample::{FlagBox, FlagSample, SquareFlags};

/// The pixels of the iso projection: a square is 64 wide and 32 high, a level 192 high; the window is 1280 by 832 round the followed place.
const HALF_SQUARE_WIDTH: f64 = 64.0;
const HALF_SQUARE_HEIGHT: f64 = 32.0;
const LEVEL_HEIGHT: f64 = 192.0;
const CAMERA_CENTRE: (f64, f64) = (640.0, 416.0);
/// The `tf` of an update at 60 a second; the number is the share of a 30 a second update the update is.
const TF_AT_30_PER_SECOND: f64 = 30.0;
const MULTIPLIER_STEPS: u32 = 20;

const CAN_SEE: u32 = 1;
const COULD_SEE: u32 = 2;
const SEEN: u32 = 4;

/// What the header says of the run.
#[derive(Debug, Clone, PartialEq)]
pub struct FlagHeader {
	pub scenario: String,
	pub area: FlagBox,
	pub settle: u64,
	pub updates: u64,
	pub start: (f64, f64, i32),
	pub updates_per_second: f64,
	pub started_unix_ms: u64,
}

/// The header line.
pub fn header_line(facts: &FlagHeader) -> String {
	let area = &facts.area;
	json!({
		"kind": "vsh",
		"scn": facts.scenario,
		"box": [area.x0, area.y0, area.x1, area.y1, area.level],
		"settle": facts.settle,
		"updates": facts.updates,
		"start": [facts.start.0, facts.start.1, facts.start.2],
		"n0": facts.settle,
		"n": facts.settle + 1,
		"frames": false,
		"zoom": 1,
		"ms": facts.started_unix_ms,
		"x0": facts.start.0,
		"y0": facts.start.1,
	})
	.to_string()
}

/// The five characters of one square.
pub fn square_text(flags: SquareFlags) -> String {
	let mut bits = 0;
	if flags.can_see {
		bits |= CAN_SEE;
	}
	if flags.could_see {
		bits |= COULD_SEE;
	}
	if flags.seen {
		bits |= SEEN;
	}
	let steps = if flags.seen {
		MULTIPLIER_STEPS
	} else {
		0
	};
	let letter = char::from(b'a' + steps as u8);
	let light = if flags.seen {
		0xff
	} else {
		0
	};
	let mut text = String::with_capacity(5);
	let _ = write!(text, "{bits:x}{letter}{letter}{light:02x}");
	text
}

/// The `box` text of an update: the five characters of every square.
pub fn box_text(squares: &[SquareFlags]) -> String {
	squares.iter().map(|flags| square_text(*flags)).collect()
}

/// The camera that follows the played place exactly: the top-left corner of the window's picture in iso pixels.
fn camera_of(place: (f64, f64, i32)) -> (i64, i64) {
	let across = (place.0 - place.1) * HALF_SQUARE_WIDTH - CAMERA_CENTRE.0;
	let down = (place.0 + place.1) * HALF_SQUARE_HEIGHT
		- f64::from(place.2) * LEVEL_HEIGHT
		- CAMERA_CENTRE.1;
	(across as i64, down as i64)
}

/// The line of one update. `su` is the script update (the settle's updates have none and are not written).
pub fn update_line(
	facts: &FlagHeader,
	sample: &FlagSample,
	su: u64,
	wall_ms: u64,
) -> String {
	let (ox, oy) = camera_of(sample.place);
	let line: Value = json!({
		"kind": "vs",
		"scn": facts.scenario,
		"n": sample.update,
		"su": su,
		"ms": wall_ms,
		"x": sample.place.0,
		"y": sample.place.1,
		"z": sample.place.2,
		"lx": sample.look.0,
		"ly": sample.look.1,
		"aim": sample.aiming,
		"ox": ox, "oy": oy, "tx": ox, "ty": oy, "rx": 0, "ry": 0,
		"zoom": 1,
		"tf": TF_AT_30_PER_SECOND / facts.updates_per_second,
		"box": box_text(&sample.squares),
	});
	line.to_string()
}

/// The last line.
pub fn end_line(
	facts: &FlagHeader,
	last_update: u64,
) -> String {
	json!({"kind": "vse", "scn": facts.scenario, "n": last_update, "hitches": 0}).to_string()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn flags(
		can_see: bool,
		could_see: bool,
		seen: bool,
	) -> SquareFlags {
		SquareFlags {
			can_see,
			could_see,
			seen,
		}
	}

	#[test]
	fn a_square_is_five_characters_of_flags_multiplier_target_and_light() {
		assert_eq!(square_text(flags(true, true, true)), "7uuff");
		assert_eq!(square_text(flags(false, true, false)), "2aa00");
		assert_eq!(square_text(flags(false, false, true)), "4uuff");
		assert_eq!(square_text(flags(false, false, false)), "0aa00");
	}

	fn header() -> FlagHeader {
		FlagHeader {
			scenario: "t".to_owned(),
			area: FlagBox {
				x0: 10,
				y0: 20,
				x1: 12,
				y1: 21,
				level: 0,
			},
			settle: 5,
			updates: 3,
			start: (11.5, 20.5, 0),
			updates_per_second: 60.0,
			started_unix_ms: 1,
		}
	}

	#[test]
	fn the_box_runs_row_by_row_from_the_north_west_corner() {
		let area = header().area;
		assert_eq!(area.square_count(), 6);
		let squares: Vec<_> = area.squares().collect();
		assert_eq!(squares, [(10, 20), (11, 20), (12, 20), (10, 21), (11, 21), (12, 21)]);
	}

	#[test]
	fn the_camera_follows_the_place_as_the_stock_probe_logs_it() {
		// a row of the stock probe: place (10792.49707, 9096.521484) at level 0 has the camera at (107902, 636032)
		assert_eq!(camera_of((10792.49707, 9096.521484, 0)), (107902, 636032));
	}

	#[test]
	fn the_lines_carry_what_the_readers_of_the_stock_probe_need() {
		let facts = header();
		let head: Value = serde_json::from_str(&header_line(&facts)).unwrap();
		assert_eq!(head["kind"], "vsh");
		assert_eq!(head["box"], json!([10, 20, 12, 21, 0]));
		let sample = FlagSample {
			update: 6,
			place: (11.5, 20.5, 0),
			look: (1.0, 0.0),
			aiming: false,
			squares: vec![flags(true, true, true); 6],
		};
		let row: Value = serde_json::from_str(&update_line(&facts, &sample, 0, 17)).unwrap();
		assert_eq!(row["kind"], "vs");
		assert_eq!(row["su"], 0);
		assert_eq!(row["tf"], 0.5);
		assert_eq!(row["box"].as_str().unwrap(), "7uuff".repeat(6));
		assert_eq!(row["lx"], 1.0);
	}
}
