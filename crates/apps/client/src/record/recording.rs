//! The file a recording is: the header line, then one line for each frame; and the folder beside it that holds the start state of the cache folder.

use std::path::{Path, PathBuf};
use std::time::Duration;

use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_render_window::play::{CameraFacts, PlayInput};
use pz_render_ui::HostEvent;
use serde_json::{Value, json};

/// The name of the file of a recording, in its folder.
pub const EVENTS_FILE: &str = "events.jsonl";
/// The folder of a recording that holds the cache folder as it was at the start.
pub const START_FOLDER: &str = "start";
/// A frame whose number is a multiple of this carries the observation even when it did not change, so that the log keeps a line a second or so while nothing changes.
pub const OBSERVATION_PERIOD: u64 = 60;
/// The format of the file; a replay refuses another.
pub const FORMAT: u64 = 1;

/// What a replay needs to make the same start: the command line, the window, the video modes the screens list.
#[derive(Debug, Clone, PartialEq)]
pub struct Header {
	/// The words of the original command line after the program's name.
	pub argv: Vec<String>,
	pub window: (u32, u32),
	pub display_modes: Vec<(u32, u32)>,
	/// A harness's menu driver script was in use (`PZR_MENU_DRIVER`); its copy is in the start folder.
	pub driver: bool,
	/// The seed of the Lua host's random generator (a run draws it from the clock; the replay pins it).
	pub seed: u64,
	/// The environment variables of ours (`PZR_*`) the run had: the options that can be given by a variable (`PZR_SET`, `PZR_PROFILE`, `PZR_INSTALL`) are part of the run.
	pub env: Vec<(String, String)>,
}

/// The name of the copy of the menu driver script in the start folder.
pub const DRIVER_FILE: &str = "pzr-menu-driver.lua";

/// The camera numbers a frame hands the interface (`share_camera`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraNumbers {
	pub stock: bool,
	pub offsets: (i32, i32),
	pub pan: (i32, i32),
	pub zoom: f32,
}

/// One frame of the session.
#[derive(Debug, Clone)]
pub struct FrameLine {
	pub frame: u64,
	pub ms: f64,
	pub window: (u32, u32),
	pub camera: Option<CameraNumbers>,
	pub events: Vec<HostEvent>,
	/// What the game was stepped with this frame, in order (the first step of a game has no keys and no time).
	pub plays: Vec<PlayInput>,
	/// The observation of the frame (`observation::observe`).
	pub observation: String,
}

/// A recording read from disk.
#[derive(Debug)]
pub struct Recording {
	pub folder: PathBuf,
	pub header: Header,
	pub frames: Vec<FrameLine>,
}

pub fn header_line(header: &Header) -> String {
	json!({
		"kind": "header", "format": FORMAT, "argv": header.argv, "window": [header.window.0, header.window.1], "driver": header.driver, "seed": header.seed,
		"env": header.env.iter().map(|(name, value)| json!([name, value])).collect::<Vec<_>>(),
		"display_modes": header.display_modes.iter().map(|(w, h)| json!([w, h])).collect::<Vec<_>>(),
	})
	.to_string()
}

fn event_json(event: &HostEvent) -> Value {
	match *event {
		HostEvent::Pointer(x, y) => json!(["p", f64::from(x), f64::from(y)]),
		HostEvent::ButtonDown(button) => json!(["bd", button]),
		HostEvent::ButtonUp(button) => json!(["bu", button]),
		HostEvent::Wheel(notches) => json!(["w", notches]),
		HostEvent::KeyDown(code) => json!(["kd", code]),
		HostEvent::KeyRepeat(code) => json!(["kr", code]),
		HostEvent::KeyUp(code) => json!(["ku", code]),
		HostEvent::Char(character) => json!(["c", character.to_string()]),
	}
}

fn number(value: &Value, index: usize) -> Option<f64> {
	value.get(index)?.as_f64()
}

fn event_of(value: &Value) -> Option<HostEvent> {
	let kind = value.get(0)?.as_str()?;
	let whole = |index: usize| value.get(index).and_then(Value::as_u64);
	Some(match kind {
		"p" => HostEvent::Pointer(number(value, 1)? as f32, number(value, 2)? as f32),
		"bd" => HostEvent::ButtonDown(whole(1)? as usize),
		"bu" => HostEvent::ButtonUp(whole(1)? as usize),
		"w" => HostEvent::Wheel(value.get(1)?.as_i64()? as i32),
		"kd" => HostEvent::KeyDown(whole(1)? as u16),
		"kr" => HostEvent::KeyRepeat(whole(1)? as u16),
		"ku" => HostEvent::KeyUp(whole(1)? as u16),
		"c" => HostEvent::Char(value.get(1)?.as_str()?.chars().next()?),
		_ => return None,
	})
}

fn held_bits(held: HeldDirections) -> u64 {
	u64::from(held.up) | u64::from(held.down) << 1 | u64::from(held.left) << 2 | u64::from(held.right) << 3
}

fn held_of(bits: u64) -> HeldDirections {
	HeldDirections { up: bits & 1 != 0, down: bits & 2 != 0, left: bits & 4 != 0, right: bits & 8 != 0 }
}

fn gait_bits(gait: HeldGaitKeys) -> u64 {
	[gait.run, gait.sprint, gait.run_pressed, gait.sprint_pressed, gait.sneak, gait.sneak_pressed, gait.interact, gait.interact_shift, gait.shove_pressed]
		.iter()
		.enumerate()
		.fold(0, |bits, (place, on)| bits | u64::from(*on) << place)
}

fn gait_of(bits: u64) -> HeldGaitKeys {
	let on = |place: u32| bits >> place & 1 != 0;
	HeldGaitKeys {
		run: on(0),
		sprint: on(1),
		run_pressed: on(2),
		sprint_pressed: on(3),
		sneak: on(4),
		sneak_pressed: on(5),
		interact: on(6),
		interact_shift: on(7),
		shove_pressed: on(8),
	}
}

fn play_json(play: &PlayInput) -> Value {
	let camera = &play.camera;
	json!([
		held_bits(play.held), gait_bits(play.gait), play.elapsed.as_nanos() as u64,
		[camera.centre.0, camera.centre.1, camera.pan.0, camera.pan.1, f64::from(camera.zoom), camera.aiming, camera.aim_point.map(|(x, y)| json!([x, y]))],
	])
}

fn play_of(value: &Value) -> Option<PlayInput> {
	let camera = value.get(3)?;
	let aim = camera.get(6).and_then(|point| Some((number(point, 0)?, number(point, 1)?)));
	Some(PlayInput {
		held: held_of(value.get(0)?.as_u64()?),
		gait: gait_of(value.get(1)?.as_u64()?),
		elapsed: Duration::from_nanos(value.get(2)?.as_u64()?),
		camera: CameraFacts {
			centre: (number(camera, 0)?, number(camera, 1)?),
			pan: (number(camera, 2)? as i32, number(camera, 3)? as i32),
			zoom: number(camera, 4)? as f32,
			aiming: camera.get(5)?.as_bool()?,
			aim_point: aim,
			attack_held: false,
		},
	})
}

/// The line of a frame. The window and the camera are written when they differ from the frame before's (`previous`).
pub fn frame_line(frame: &FrameLine, previous: Option<&FrameLine>) -> String {
	let mut line = json!({ "f": frame.frame, "ms": frame.ms });
	if previous.is_none_or(|before| before.window != frame.window) {
		line["w"] = json!([frame.window.0, frame.window.1]);
	}
	if let Some(camera) = frame.camera
		&& previous.and_then(|before| before.camera) != Some(camera)
	{
		line["cam"] = json!([camera.stock, camera.offsets.0, camera.offsets.1, camera.pan.0, camera.pan.1, f64::from(camera.zoom)]);
	}
	if !frame.events.is_empty() {
		line["ev"] = Value::Array(frame.events.iter().map(event_json).collect());
	}
	if !frame.plays.is_empty() {
		line["play"] = Value::Array(frame.plays.iter().map(play_json).collect());
	}
	// the place changes at nearly every frame of a walk and is short; the rest (square, facing, the lists) changes seldom and is long
	let (place, rest) = frame.observation.split_once('|').unwrap_or((frame.observation.as_str(), ""));
	let (before_place, before_rest) = previous.map_or(("", ""), |before| before.observation.split_once('|').unwrap_or((before.observation.as_str(), "")));
	let periodic = frame.frame % OBSERVATION_PERIOD == 0;
	if previous.is_none() || place != before_place || periodic {
		line["pl"] = Value::String(place.to_owned());
	}
	if previous.is_none() || rest != before_rest || periodic {
		line["st"] = Value::String(rest.to_owned());
	}
	line.to_string()
}

/// Reads the folder of a recording.
pub fn load(folder: &Path) -> Result<Recording, String> {
	let text = std::fs::read_to_string(folder.join(EVENTS_FILE)).map_err(|why| format!("{}: {why}", folder.join(EVENTS_FILE).display()))?;
	let mut lines = text.lines();
	let head: Value = serde_json::from_str(lines.next().ok_or("the recording is empty")?).map_err(|why| format!("the header: {why}"))?;
	if head.get("format").and_then(Value::as_u64) != Some(FORMAT) {
		return Err("the recording is of another format".to_owned());
	}
	let size = |value: Option<&Value>| Some((value?.get(0)?.as_u64()? as u32, value?.get(1)?.as_u64()? as u32));
	let header = Header {
		argv: head["argv"].as_array().map(|words| words.iter().filter_map(|word| word.as_str().map(str::to_owned)).collect()).unwrap_or_default(),
		window: size(head.get("window")).ok_or("the header has no window")?,
		display_modes: head["display_modes"].as_array().map(|modes| modes.iter().filter_map(|mode| size(Some(mode))).collect()).unwrap_or_default(),
		driver: head["driver"].as_bool().unwrap_or(false),
		seed: head["seed"].as_u64().ok_or("the header has no seed")?,
		env: head["env"].as_array().map(|pairs| pairs.iter().filter_map(|pair| Some((pair.get(0)?.as_str()?.to_owned(), pair.get(1)?.as_str()?.to_owned()))).collect()).unwrap_or_default(),
	};
	let mut frames: Vec<FrameLine> = Vec::new();
	for (number, line) in lines.enumerate() {
		let value: Value = serde_json::from_str(line).map_err(|why| format!("line {}: {why}", number + 2))?;
		let before = frames.last();
		let window = size(value.get("w")).or(before.map(|frame| frame.window)).unwrap_or(header.window);
		let camera = match value.get("cam") {
			Some(cam) => Some(CameraNumbers {
				stock: cam.get(0).and_then(Value::as_bool).unwrap_or(false),
				offsets: (number_at(cam, 1) as i32, number_at(cam, 2) as i32),
				pan: (number_at(cam, 3) as i32, number_at(cam, 4) as i32),
				zoom: number_at(cam, 5) as f32,
			}),
			None => before.and_then(|frame| frame.camera),
		};
		frames.push(FrameLine {
			frame: value["f"].as_u64().unwrap_or(0),
			ms: value["ms"].as_f64().unwrap_or(0.0),
			window,
			camera,
			events: value.get("ev").and_then(Value::as_array).map(|events| events.iter().filter_map(event_of).collect()).unwrap_or_default(),
			plays: value.get("play").and_then(Value::as_array).map(|plays| plays.iter().filter_map(play_of).collect()).unwrap_or_default(),
			observation: observation_of(&value, before),
		});
	}
	Ok(Recording { folder: folder.to_owned(), header, frames })
}

/// The observation of a frame: its place and the rest, each taken from the frame before's when the line leaves it out.
fn observation_of(value: &Value, before: Option<&FrameLine>) -> String {
	let (before_place, before_rest) = before.map_or(("", ""), |frame| frame.observation.split_once('|').unwrap_or((frame.observation.as_str(), "")));
	let place = value.get("pl").and_then(Value::as_str).unwrap_or(before_place);
	let rest = value.get("st").and_then(Value::as_str).unwrap_or(before_rest);
	format!("{place}|{rest}")
}

fn number_at(value: &Value, index: usize) -> f64 {
	number(value, index).unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_frame_written_and_read_again_is_the_same_frame() {
		let play = PlayInput {
			held: HeldDirections { up: true, down: false, left: true, right: false },
			gait: HeldGaitKeys { run: true, run_pressed: true, ..HeldGaitKeys::default() },
			elapsed: Duration::from_nanos(13_888_889),
			camera: CameraFacts { centre: (10.5, 20.25), pan: (3, -4), zoom: 1.5, aiming: true, aim_point: Some((1.25, 2.5)), attack_held: false },
		};
		let frame = FrameLine {
			frame: 7,
			ms: 1234.5,
			window: (2560, 1440),
			camera: Some(CameraNumbers { stock: true, offsets: (5, -6), pan: (1, 2), zoom: 1.34 }),
			events: vec![HostEvent::Pointer(640.5, 359.0), HostEvent::ButtonDown(0), HostEvent::KeyDown(36), HostEvent::Wheel(-1), HostEvent::Char('x')],
			plays: vec![play],
			observation: "1 2 0|a|b".to_owned(),
		};
		let folder = std::env::temp_dir().join(format!("pz-recording-test-{}", std::process::id()));
		std::fs::create_dir_all(&folder).expect("folder");
		let header = Header { argv: vec!["-nosound".to_owned()], window: (2560, 1440), display_modes: vec![(1920, 1080)], driver: false, seed: 77, env: vec![("PZR_PROFILE".to_owned(), "faithful".to_owned())] };
		std::fs::write(folder.join(EVENTS_FILE), format!("{}\n{}\n", header_line(&header), frame_line(&frame, None))).expect("write");
		let read = load(&folder).expect("a recording");
		let _ = std::fs::remove_dir_all(&folder);
		assert_eq!(read.header, header);
		assert_eq!(format!("{:?}", read.frames), format!("{:?}", vec![frame]));
	}
}
