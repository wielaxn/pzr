//! The position log's file (`--position-log`): written as the run goes, a frame's lines at a time, so that a client that is killed
//! (the window closed, SIGTERM, a panic) leaves everything up to its last frame on disk: the lines are handed to the operating system in
//! one write after each frame, with no buffer of ours in between.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use pz_core::local_config::repo_root;
use pz_render_window::play::CameraFacts;
use serde_json::Value;

use crate::args::ClientRun;
use crate::logic::position_log_line::{HeaderFacts, end_line, header_line, update_line};
use crate::types::position_sample::{FrameNote, PositionSample};

/// The keys of the lock file that name the game build the run is pinned to.
const BUILD_KEYS: [&str; 3] = ["steam_build_id", "game_version_constant", "pinned_on"];

/// The pinned build, from the repository's lock file; `null` for what cannot be read.
pub fn pinned_build() -> Value {
	let lock = std::fs::read_to_string(repo_root().join("research-lock.json"))
		.ok()
		.and_then(|text| serde_json::from_str::<Value>(&text).ok());
	let mut build = serde_json::Map::new();
	for key in BUILD_KEYS {
		build.insert(key.to_owned(), lock.as_ref().map_or(Value::Null, |lock| lock[key].clone()));
	}
	Value::Object(build)
}

/// The open log file and what it has written.
pub struct PositionLog {
	file: Option<File>,
	started: Instant,
	/// The header waits for the first frame, which knows the zoom.
	header: Option<HeaderFacts>,
	line: String,
	frames: u64,
	lines: u64,
	last_update: u64,
}

impl PositionLog {
	/// Opens `path` for the run, replacing a file of an earlier run.
	pub fn create(
		path: &Path,
		header: HeaderFacts,
	) -> Result<PositionLog, String> {
		let file = File::create(path)
			.map_err(|why| format!("cannot write the position log {}: {why}", path.display()))?;
		Ok(PositionLog {
			file: Some(file),
			started: Instant::now(),
			header: Some(header),
			line: String::new(),
			frames: 0,
			lines: 0,
			last_update: 0,
		})
	}

	/// Notes the wall clock of the header, now.
	pub fn now_unix_ms() -> u64 {
		SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
	}

	/// Writes the lines of one frame: `samples` are the updates it ran (taken), `drawn` is where its picture draws the player.
	pub fn record_frame(
		&mut self,
		samples: &mut Vec<PositionSample>,
		drawn: ([f64; 3], f64),
		camera: CameraFacts,
	) {
		self.frames += 1;
		self.write_header_once(camera.zoom);
		if samples.is_empty() {
			return;
		}
		let wall_ms = self.started.elapsed().as_millis() as u64;
		let last = samples.len() - 1;
		for (index, sample) in samples.iter().enumerate() {
			let note = FrameNote {
				wall_ms,
				frame: self.frames,
				drawn: (index == last).then_some(drawn),
				camera_centre: camera.centre,
				camera_pan: camera.pan,
				zoom: camera.zoom,
				aiming: camera.aiming,
			};
			self.line.push_str(&update_line(sample, &note));
			self.line.push('\n');
			self.lines += 1;
			self.last_update = sample.update;
		}
		samples.clear();
		self.flush_lines();
	}

	/// Ends the log in order: a last line with the totals.
	pub fn finish(&mut self) {
		let wall_ms = self.started.elapsed().as_millis() as u64;
		self.line.push_str(&end_line(self.last_update, wall_ms, self.lines + 1));
		self.line.push('\n');
		self.flush_lines();
		if let Some(file) = self.file.as_ref() {
			let _ = file.sync_data();
		}
	}

	fn write_header_once(
		&mut self,
		zoom: f32,
	) {
		if let Some(mut header) = self.header.take() {
			header.zoom = zoom;
			self.line.push_str(&header_line(&header));
			self.line.push('\n');
			self.lines += 1;
		}
	}

	/// Hands the pending lines to the operating system in one write. A failure is told once and stops the log; the game goes on.
	fn flush_lines(&mut self) {
		let Some(file) = self.file.as_mut() else {
			self.line.clear();
			return;
		};
		if let Err(why) = file.write_all(self.line.as_bytes()) {
			eprintln!("WARNING: the position log stopped: {why}");
			self.file = None;
		}
		self.line.clear();
	}
}

/// The header's facts: the run's install, settings and renderer, and the place the player starts at. The zoom is filled in by the first
/// frame.
pub fn header_for_run(
	run: &ClientRun,
	updates_per_second: f64,
	start_place: (f64, f64, i32),
) -> HeaderFacts {
	let options = &run.window;
	HeaderFacts {
		install: options.install.display().to_string(),
		build: pinned_build(),
		profile_and_settings: options.settings.clone(),
		settings_file: options.settings_file.as_ref().map(|path| path.display().to_string()),
		renderer: format!("{:?}", options.renderer).to_lowercase(),
		animation: run.animation,
		lua: run.lua,
		window: options.size,
		updates_per_second,
		every: run.position_log.as_ref().map_or(1, |request| request.every),
		start_place,
		zoom: 1.0,
		started_unix_ms: PositionLog::now_unix_ms(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::types::position_sample::KeysHeld;
	use pz_collision::CollidedSides;
	use serde_json::json;

	fn sample(update: u64) -> PositionSample {
		PositionSample {
			update,
			keys: KeysHeld::default(),
			gait: None,
			place: (1.0 + update as f64, 2.0, 0),
			facing: 0.0,
			body_angle: 0.0,
			speed: 0.0,
			wanted_speed: None,
			collided: CollidedSides::default(),
			blocker: None,
			square: (1, 2),
			blocked: Vec::new(),
			room: None,
			animation: None,
		}
	}

	fn header() -> HeaderFacts {
		HeaderFacts {
			install: "/game".to_owned(),
			build: Value::Null,
			profile_and_settings: Vec::new(),
			settings_file: None,
			renderer: "vanilla".to_owned(),
			animation: true,
			lua: false,
			window: (640, 360),
			updates_per_second: 60.0,
			every: 1,
			start_place: (1.0, 2.0, 0),
			zoom: 1.0,
			started_unix_ms: 0,
		}
	}

	#[test]
	fn a_log_is_a_header_then_updates_then_an_end_line_and_only_the_last_update_of_a_frame_is_drawn()
	 {
		let path = std::env::temp_dir()
			.join(format!("pzr-position-log-test-{}.jsonl", std::process::id()));
		let mut log = PositionLog::create(&path, header()).expect("a file");
		let camera = CameraFacts {
			zoom: 0.5,
			..CameraFacts::default()
		};
		let mut samples = vec![sample(1), sample(2)];
		log.record_frame(&mut samples, ([2.0, 2.0, 0.0], 0.0), camera);
		assert!(samples.is_empty());
		log.record_frame(&mut Vec::new(), ([2.0, 2.0, 0.0], 0.0), camera);
		log.record_frame(&mut vec![sample(3)], ([3.0, 2.0, 0.0], 0.0), camera);
		log.finish();
		let text = std::fs::read_to_string(&path).expect("the file");
		let _ = std::fs::remove_file(&path);
		let lines: Vec<Value> =
			text.lines().map(|l| serde_json::from_str(l).expect("JSON")).collect();
		let kinds: Vec<&str> = lines.iter().map(|l| l["kind"].as_str().unwrap()).collect();
		assert_eq!(kinds, ["header", "update", "update", "update", "end"]);
		assert_eq!(lines[0]["zoom"], 0.5, "the header has the zoom of the first frame");
		assert_eq!(lines[1]["drawn"], Value::Null);
		assert_eq!(lines[2]["drawn"], json!([2.0, 2.0, 0.0]));
		assert_eq!(lines[3]["frame"], 3);
		assert_eq!(lines[4]["updates"], 3);
	}
}
