//! The bone log's files (`--bone-log DIR`, `--bone-dump DIR`): written as the run goes, a frame's records at a time, in one write after each
//! frame, so that a client that is killed leaves everything up to its last frame on disk. Nothing exists in a run that did not ask for one.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::args::{BoneKind, BoneRequest};
use crate::ecs::resources::bone_samples::BoneSamples;
use crate::logic::bone_log_line::{HeaderFacts, WhenNoted, dump_text, header_line, record_line};
use crate::play::position_log::PositionLog;
use crate::types::bone_sample::BoneNames;

/// The name of the log's file inside its folder.
pub const LOG_FILE: &str = "bones.jsonl";

/// Where the records go.
enum Sink {
	/// One file with a header line and a line for each noted update.
	Log {
		file: Option<File>,
		facts: HeaderFacts,
		header_written: bool,
	},
	/// One file for each noted update, `<scenario>_<script update>.json`.
	Dumps {
		dir: PathBuf,
		name: String,
		settle: u64,
	},
}

// pzr:ext D358 the player's bones are written to files on request (a log of every update, or a script's dumps), which the stock cannot do
/// The open folder and what it has written.
pub struct BoneLog {
	sink: Sink,
	started: Instant,
	frames: u64,
}

impl BoneLog {
	/// Makes the folder of the run's request.
	pub fn create(
		request: &BoneRequest,
		updates_per_second: f64,
	) -> Result<BoneLog, String> {
		std::fs::create_dir_all(&request.dir).map_err(|why| {
			format!("cannot make the bone folder {}: {why}", request.dir.display())
		})?;
		let sink = match &request.kind {
			BoneKind::Every(every) => Sink::Log {
				file: Some(create_log_file(&request.dir)?),
				facts: HeaderFacts {
					every: *every,
					updates_per_second,
					started_unix_ms: PositionLog::now_unix_ms(),
				},
				header_written: false,
			},
			BoneKind::Shots {
				name,
				settle,
				..
			} => Sink::Dumps {
				dir: request.dir.clone(),
				name: name.clone(),
				settle: *settle,
			},
		};
		Ok(BoneLog {
			sink,
			started: Instant::now(),
			frames: 0,
		})
	}

	/// Writes the records of the updates a frame ran (taken from `samples`).
	pub fn record_frame(
		&mut self,
		samples: &mut BoneSamples,
	) {
		self.frames += 1;
		if samples.waiting.is_empty() {
			return;
		}
		let Some(names) = samples.names.clone() else {
			samples.waiting.clear();
			return;
		};
		let when = WhenNoted {
			wall_ms: self.started.elapsed().as_millis() as u64,
			frame: self.frames,
		};
		let mut text = String::new();
		match &mut self.sink {
			Sink::Log {
				file,
				facts,
				header_written,
			} => {
				if !*header_written {
					text.push_str(&header_line(facts, &names));
					text.push('\n');
					*header_written = true;
				}
				for sample in samples.waiting.drain(..) {
					text.push_str(&record_line(&sample, &when));
					text.push('\n');
				}
				write_once(file, &text);
			}
			Sink::Dumps {
				dir,
				name,
				settle,
			} => {
				for sample in samples.waiting.drain(..) {
					write_dump(dir, name, *settle, &sample, &names);
				}
			}
		}
	}
}

fn create_log_file(dir: &Path) -> Result<File, String> {
	let path = dir.join(LOG_FILE);
	File::create(&path)
		.map_err(|why| format!("cannot write the bone log {}: {why}", path.display()))
}

/// Hands the text to the operating system in one write. A failure is told once and stops the log; the game goes on.
fn write_once(
	file: &mut Option<File>,
	text: &str,
) {
	let Some(open) = file.as_mut() else {
		return;
	};
	if let Err(why) = open.write_all(text.as_bytes()) {
		eprintln!("WARNING: the bone log stopped: {why}");
		*file = None;
	}
}

fn write_dump(
	dir: &Path,
	name: &str,
	settle: u64,
	sample: &crate::types::bone_sample::BoneSample,
	names: &BoneNames,
) {
	let script_update = sample.update.saturating_sub(settle + 1);
	let path = dir.join(format!("{name}_{script_update}.json"));
	if let Err(why) = std::fs::write(&path, dump_text(sample, names)) {
		eprintln!("WARNING: cannot write the bone dump {}: {why}", path.display());
	}
}
