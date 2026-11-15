//! The key script of the player-motion harness (`pzr script FILE.jsonl`): the keys held at each update of a run, read from JSON lines,
//! the same file the stock replay reads (`tools/parity/player_motion/scripts.py` describes the format).
//!
//! ```text
//! {"kind":"scenario","name":"reversal_run_da","actor":"player","start":[10690.5,9377.5,0],"facing":[0.7,0.7],"settle":120,"updates":340}
//! {"u":0,"keys":"RD"}
//! {"u":70,"keys":"RA"}
//! ```
//!
//! A head may also carry `"box":[x0,y0,x1,y1]`, the squares the flag log (`--flag-log`) writes for each update.
//!
//! `facing` is the way the character stands from the first update of the settle, a vector in world east and south (`[0,1]` south, `[-1,0]`
//! west); a head without it leaves the character at the game's own start facing.
//!
//! `keys` is a set of letters: W A S D (forward, left, backward, right), R run, P sprint, C sneak, E interact. A line replaces the set from its update
//! on. Update 0 is the first update after the settle: the player stands still for `settle` updates before it.
//!
//! A pointer line, `{"u":-50,"mouse":[400,0],"button":"right"}`, says where the pointer is (`mouse`: pixels on the screen from the
//! character's place, x right, y down) and whether the aim button is held (`button`: `right` or `none`); each stays as it is until a line
//! changes it. A negative `u` is in the settle; every pointer line with a `u` before the settle's start counts from the settle's start.

use serde_json::Value;

/// The letters of the keys a script may hold.
const KEY_LETTERS: &str = "WASDRPCE";

/// The keys held at one update.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScriptKeys {
	pub forward: bool,
	pub left: bool,
	pub backward: bool,
	pub right: bool,
	pub run: bool,
	pub sprint: bool,
	pub sneak: bool,
	/// The interact key.
	pub interact: bool,
	/// The aim button (the right mouse button) is held.
	pub aim: bool,
	/// Where the pointer is, in screen pixels from the character's place (x right, y down); `None` until a line says.
	pub pointer: Option<(i32, i32)>,
	/// The pan-camera key is held (`"button":"pan"`): the camera looks towards the pointer, the character does not aim.
	pub pan: bool,
	/// Where the pointer is as an absolute screen pixel (`"screen":[x, y]`, to point at something on the screen such as the HUD).
	pub screen: Option<(i32, i32)>,
}

impl ScriptKeys {
	/// While the aim button is held and a pointer is set: the world point (east, south) under the pointer for a character at `at`, the point
	/// the aiming character faces. The pointer keeps its place on the screen while the camera follows the character, so the point moves with it.
	pub fn aim_point(
		&self,
		at: (f64, f64),
	) -> Option<(f64, f64)> {
		let (dx, dy) = self.pointer.filter(|_| self.aim)?;
		let (east, south) = pointer_world_offset(f64::from(dx), f64::from(dy));
		Some((at.0 + east, at.1 + south))
	}

	/// The keys a set of letters names; a letter that is not a key is an error.
	pub fn from_letters(letters: &str) -> Result<ScriptKeys, String> {
		if let Some(bad) = letters.chars().find(|letter| !KEY_LETTERS.contains(*letter)) {
			return Err(format!("{bad:?} is not a key letter (use {KEY_LETTERS})"));
		}
		let held = |letter: char| letters.contains(letter);
		Ok(ScriptKeys {
			forward: held('W'),
			left: held('A'),
			backward: held('S'),
			right: held('D'),
			run: held('R'),
			sprint: held('P'),
			sneak: held('C'),
			interact: held('E'),
			aim: false,
			pointer: None,
			pan: false,
			screen: None,
		})
	}
}

/// A script: where the player starts, how long it stands still first, how many updates it runs, and the keys from each update on.
#[derive(Debug, Clone, PartialEq)]
pub struct InputScript {
	pub name: String,
	pub start: (f64, f64, i32),
	/// The way the character stands before the settle, in radians (east 0, south a quarter turn); `None` when the head names none: the game's
	/// own start facing.
	pub facing: Option<f64>,
	pub settle: u64,
	pub updates: u64,
	/// The script updates the head lists in `shots`: where the stock takes its pictures and bone dumps, and `--bone-dump` writes its files.
	pub shots: Vec<u64>,
	/// The squares the flag log (`--flag-log`) writes at every update, `[x0, y0, x1, y1]` on the level of `start` (the head's `"box"`); `None`: 27 by 21 squares
	/// round the start place.
	pub flag_box: Option<[i32; 4]>,
	/// The key sets in the order of their update numbers.
	changes: Vec<(i64, ScriptKeys)>,
	/// The pointer states (aim button, place) in the order of their update numbers.
	pointer_changes: Vec<PointerState>,
}

/// The pointer's state from one update on: the button (none, right or the pan key), the offset from the character, an absolute place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PointerState {
	from: i64,
	aim: bool,
	pan: bool,
	pointer: Option<(i32, i32)>,
	screen: Option<(i32, i32)>,
}

impl InputScript {
	/// Reads the JSON lines of a script. An event line is refused with the events this client can run (none yet).
	pub fn parse(text: &str) -> Result<InputScript, String> {
		let mut lines = text.lines().filter(|line| !line.trim().is_empty()).enumerate();
		let (_, first) = lines.next().ok_or("the script is empty")?;
		let head: Value = serde_json::from_str(first).map_err(|why| format!("line 1: {why}"))?;
		if head["kind"] != "scenario" {
			return Err("line 1 must be the scenario line (\"kind\":\"scenario\")".to_owned());
		}
		let mut script = InputScript {
			name: head["name"].as_str().unwrap_or("script").to_owned(),
			start: start_of(&head)?,
			facing: facing_of(&head)?,
			settle: head["settle"].as_u64().unwrap_or(0),
			updates: head["updates"].as_u64().ok_or("the scenario line needs \"updates\"")?,
			shots: shots_of(&head)?,
			flag_box: box_of(&head)?,
			changes: Vec::new(),
			pointer_changes: Vec::new(),
		};
		for (index, text) in lines {
			let line: Value =
				serde_json::from_str(text).map_err(|why| format!("line {}: {why}", index + 1))?;
			script.add_line(&line).map_err(|why| format!("line {}: {why}", index + 1))?;
		}
		Ok(script)
	}

	fn add_line(
		&mut self,
		line: &Value,
	) -> Result<(), String> {
		if let Some(event) = line["event"].as_str() {
			return Err(format!(
				"event {event:?} cannot be run by this client yet (events run: none; keys only)"
			));
		}
		let update = line["u"].as_i64().ok_or("a line needs \"u\"")?;
		if line.get("mouse").is_some() || line.get("button").is_some() {
			return self.add_pointer_line(update, line);
		}
		let letters = line["keys"].as_str().ok_or("a key line needs \"keys\"")?;
		if self.changes.last().is_some_and(|(last, _)| *last > update) {
			return Err("the updates must not go back".to_owned());
		}
		self.changes.push((update, ScriptKeys::from_letters(letters)?));
		Ok(())
	}

	fn add_pointer_line(
		&mut self,
		update: i64,
		line: &Value,
	) -> Result<(), String> {
		let before = self.pointer_changes.last().copied().unwrap_or(PointerState {
			from: update,
			aim: false,
			pan: false,
			pointer: None,
			screen: None,
		});
		let (aim, pan) = match line["button"].as_str() {
			Some("right") => (true, false),
			Some("pan") => (false, true),
			Some("none") => (false, false),
			Some(other) => return Err(format!("\"button\" is right, pan or none, not {other:?}")),
			None => (before.aim, before.pan),
		};
		let pointer = match line.get("mouse") {
			Some(mouse) => Some(pointer_of(mouse)?),
			None => before.pointer,
		};
		let screen = match line.get("screen") {
			Some(place) => Some(pointer_of(place)?),
			None => before.screen,
		};
		self.pointer_changes.push(PointerState {
			from: update,
			aim,
			pan,
			pointer,
			screen,
		});
		Ok(())
	}

	/// The keys and the pointer at script update `update` (negative during the settle: the keys are none there, and a pointer line from
	/// before the settle counts from its start).
	pub fn keys_at(
		&self,
		update: i64,
	) -> ScriptKeys {
		let mut keys = self
			.changes
			.iter()
			.take_while(|(from, _)| *from <= update)
			.last()
			.map_or_else(ScriptKeys::default, |(_, keys)| *keys);
		let settle_start = -(self.settle as i64);
		let pointer = self
			.pointer_changes
			.iter()
			.take_while(|state| state.from.max(settle_start) <= update)
			.last();
		if let Some(state) = pointer {
			keys.aim = state.aim;
			keys.pan = state.pan;
			keys.pointer = state.pointer;
			keys.screen = state.screen;
		}
		keys
	}
}

fn pointer_of(mouse: &Value) -> Result<(i32, i32), String> {
	let pair = mouse.as_array().filter(|pair| pair.len() == 2).ok_or("\"mouse\" is [dx, dy]")?;
	let number = |index: usize| {
		pair[index].as_f64().map(|v| v.round() as i32).ok_or("\"mouse\" is [dx, dy]")
	};
	Ok((number(0)?, number(1)?))
}

/// The world's east and south offset, in tiles, of a pointer offset on the screen (`dx` right, `dy` down) at zoom 1: the screen shows a
/// square 64 pixels wide and 32 high, so a step east is (32, 16) pixels and a step south (-32, 16). The offset is measured from the point
/// the aim is measured from (the character's chest), so this is the direction and distance from the character to the point under the pointer.
pub fn pointer_world_offset(
	dx: f64,
	dy: f64,
) -> (f64, f64) {
	const HALF_TILE_WIDTH: f64 = 32.0;
	const HALF_TILE_HEIGHT: f64 = 16.0;
	let east_plus_south = dy / HALF_TILE_HEIGHT;
	let east_minus_south = dx / HALF_TILE_WIDTH;
	((east_plus_south + east_minus_south) / 2.0, (east_plus_south - east_minus_south) / 2.0)
}

/// The same as a unit direction. `None` for no offset. This is what the aim input faces: the direction from the character to the pointer.
pub fn screen_offset_to_world(
	dx: f64,
	dy: f64,
) -> Option<(f64, f64)> {
	let (east, south) = pointer_world_offset(dx, dy);
	let length = east.hypot(south);
	(length > 0.0).then(|| (east / length, south / length))
}

fn box_of(head: &Value) -> Result<Option<[i32; 4]>, String> {
	let Some(corners) = head.get("box") else {
		return Ok(None);
	};
	let list =
		corners.as_array().filter(|list| list.len() == 4).ok_or("\"box\" is [x0, y0, x1, y1]")?;
	let corner = |index: usize| {
		list[index].as_i64().map(|v| v as i32).ok_or("\"box\" is [x0, y0, x1, y1] in whole squares")
	};
	Ok(Some([corner(0)?, corner(1)?, corner(2)?, corner(3)?]))
}

fn start_of(head: &Value) -> Result<(f64, f64, i32), String> {
	let start = head["start"].as_array().ok_or("the scenario line needs \"start\": [x, y, z]")?;
	let number =
		|index: usize| start.get(index).and_then(Value::as_f64).ok_or("\"start\" is [x, y, z]");
	Ok((number(0)?, number(1)?, number(2)? as i32))
}

/// The head's `facing`: a vector (east, south) as the angle it points at, or `None` without the field. A vector with no length has no direction.
/// The script updates of the head's `shots` list (none when it has none).
fn shots_of(head: &Value) -> Result<Vec<u64>, String> {
	let Some(shots) = head.get("shots").filter(|value| !value.is_null()) else {
		return Ok(Vec::new());
	};
	shots
		.as_array()
		.and_then(|list| list.iter().map(Value::as_u64).collect())
		.ok_or_else(|| "\"shots\" is a list of update numbers".to_owned())
}

fn facing_of(head: &Value) -> Result<Option<f64>, String> {
	let Some(facing) = head.get("facing").filter(|value| !value.is_null()) else {
		return Ok(None);
	};
	let component = |index: usize| {
		facing.get(index).and_then(Value::as_f64).ok_or("\"facing\" is [east, south]".to_owned())
	};
	let (east, south) = (component(0)?, component(1)?);
	if east == 0.0 && south == 0.0 {
		return Err("\"facing\" needs a direction, not [0, 0]".to_owned());
	}
	Ok(Some(south.atan2(east)))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_heads_shots_are_read() {
		let script = InputScript::parse(
			r#"{"kind":"scenario","name":"t","start":[1,2,0],"updates":10,"shots":[61,62]}"#,
		)
		.unwrap();
		assert_eq!(script.shots, [61, 62]);
		assert!(
			InputScript::parse(r#"{"kind":"scenario","start":[1,2,0],"updates":1}"#)
				.unwrap()
				.shots
				.is_empty()
		);
		assert!(
			InputScript::parse(r#"{"kind":"scenario","start":[1,2,0],"updates":1,"shots":"90"}"#)
				.is_err()
		);
	}

	const SCRIPT: &str = r#"{"kind":"scenario","name":"t","start":[10.5,20.5,0],"settle":3,"updates":10}
{"u":0,"keys":"RD"}
{"u":4,"keys":"RA"}
{"u":8,"keys":""}
"#;

	fn head_with(facing: &str) -> String {
		format!("{{\"kind\":\"scenario\",\"start\":[1,2,0],{facing}\"updates\":5}}")
	}

	#[test]
	fn the_head_facing_is_the_angle_of_its_vector() {
		let angle = |facing: &str| InputScript::parse(&head_with(facing)).unwrap().facing;
		assert_eq!(angle(""), None);
		assert_eq!(angle("\"facing\":[1,0],"), Some(0.0));
		assert_eq!(angle("\"facing\":[0,1],"), Some(std::f64::consts::FRAC_PI_2));
		assert_eq!(angle("\"facing\":[0,-1],"), Some(-std::f64::consts::FRAC_PI_2));
		assert_eq!(angle("\"facing\":[-1,0],"), Some(std::f64::consts::PI));
		assert_eq!(angle("\"facing\":[0.7071,0.7071],"), Some(std::f64::consts::FRAC_PI_4));
	}

	#[test]
	fn a_head_facing_with_no_direction_is_refused() {
		assert!(InputScript::parse(&head_with("\"facing\":[0,0],")).is_err());
		assert!(InputScript::parse(&head_with("\"facing\":[1],")).is_err());
	}

	#[test]
	fn the_keys_follow_the_lines() {
		let script = InputScript::parse(SCRIPT).expect("a script");
		assert_eq!((script.settle, script.updates, script.start), (3, 10, (10.5, 20.5, 0)));
		assert!(script.keys_at(0).right && script.keys_at(0).run && !script.keys_at(0).left);
		assert!(script.keys_at(3).right);
		assert!(script.keys_at(4).left && !script.keys_at(4).right);
		assert_eq!(script.keys_at(8), ScriptKeys::default());
		assert_eq!(script.keys_at(99), ScriptKeys::default());
	}

	#[test]
	fn the_pointer_lines_set_the_aim_button_and_the_place_from_the_settle_on() {
		let text = format!(
			"{SCRIPT}{}\n",
			r#"{"u":-2,"mouse":[400,0],"button":"right"}
{"u":5,"button":"none"}"#
		);
		let script = InputScript::parse(&text).expect("a script");
		assert!(!script.keys_at(-3).aim, "before the line, nothing is held");
		assert!(script.keys_at(-3).pointer.is_none());
		let early = InputScript::parse(&text.replace("\"u\":-2", "\"u\":-90")).expect("a script");
		assert!(early.keys_at(-3).aim, "a line from before the settle counts from its start");
		assert_eq!(script.keys_at(-1).pointer, Some((400, 0)));
		assert!(script.keys_at(4).aim);
		assert!(
			!script.keys_at(5).aim && script.keys_at(5).pointer == Some((400, 0)),
			"the button went up, the pointer stayed"
		);
	}

	#[test]
	fn the_aim_point_is_the_pointer_seen_from_where_the_character_is() {
		let text = format!("{SCRIPT}{}\n", r#"{"u":0,"mouse":[64,0],"button":"right"}"#);
		let script = InputScript::parse(&text).expect("a script");
		// 64 pixels right is one square east and one north: a step east is (32, 16) pixels, a step south (-32, 16).
		let point = script.keys_at(0).aim_point((100.0, 200.0)).expect("a point");
		assert!((point.0 - 101.0).abs() < 1e-9 && (point.1 - 199.0).abs() < 1e-9, "{point:?}");
		assert_eq!(script.keys_at(-1).aim_point((100.0, 200.0)), None, "no pointer yet");
		let released = InputScript::parse(&format!("{text}{}\n", r#"{"u":3,"button":"none"}"#))
			.expect("a script");
		assert_eq!(released.keys_at(3).aim_point((0.0, 0.0)), None, "the button is up");
	}

	#[test]
	fn a_pointer_to_the_right_on_the_screen_is_north_east_in_the_world_and_down_is_south_east() {
		let (east, south) = screen_offset_to_world(400.0, 0.0).expect("a direction");
		assert!(
			(east - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-9
				&& (south + std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-9
		);
		let (east, south) = screen_offset_to_world(0.0, 300.0).expect("a direction");
		assert!(
			(east - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-9
				&& (south - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-9
		);
		assert!(screen_offset_to_world(0.0, 0.0).is_none());
	}

	#[test]
	fn a_bad_letter_or_an_event_is_an_error_naming_the_line() {
		let bad = SCRIPT.replace("RA", "RX");
		assert!(InputScript::parse(&bad).unwrap_err().contains("line 3"));
		let event = format!("{SCRIPT}{{\"u\":9,\"event\":\"spawn\"}}\n");
		assert!(InputScript::parse(&event).unwrap_err().contains("spawn"));
	}

	#[test]
	fn the_first_line_must_be_the_scenario() {
		assert!(InputScript::parse("{\"u\":0,\"keys\":\"D\"}").is_err());
		assert!(InputScript::parse("").is_err());
	}
}
