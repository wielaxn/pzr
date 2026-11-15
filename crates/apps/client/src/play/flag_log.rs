//! The flag log's file (`--flag-log DIR`): `DIR/<scenario>.jsonl`, written as the run goes, a frame's lines at a time in one write after each frame (as
//! the bone log is), so that a client that is killed leaves everything up to its last frame. Nothing exists in a run that did not ask for one.

use std::fs::File;
use std::io::Write;
use std::time::Instant;

use crate::args::FlagRequest;
use crate::ecs::resources::flag_samples::FlagSamples;
use crate::logic::flag_log_line::{FlagHeader, end_line, header_line, update_line};
use crate::play::position_log::PositionLog;

// pzr:ext D610 the flags of the played character's view over a box of squares are written to a file at every update on request, which the stock cannot do
/// The open file and what it has written.
pub struct FlagLog {
	file: Option<File>,
	header: FlagHeader,
	header_written: bool,
	started: Instant,
	last_update: u64,
}

impl FlagLog {
	/// Makes the folder and the file of the run's request.
	pub fn create(
		request: &FlagRequest,
		updates_per_second: f64,
	) -> Result<FlagLog, String> {
		std::fs::create_dir_all(&request.dir).map_err(|why| {
			format!("cannot make the flag folder {}: {why}", request.dir.display())
		})?;
		let path = request.dir.join(format!("{}.jsonl", request.name));
		let file = File::create(&path)
			.map_err(|why| format!("cannot write the flag log {}: {why}", path.display()))?;
		Ok(FlagLog {
			file: Some(file),
			header: FlagHeader {
				scenario: request.name.clone(),
				area: request.area,
				settle: request.settle,
				updates: request.updates,
				start: request.start,
				updates_per_second,
				started_unix_ms: PositionLog::now_unix_ms(),
			},
			header_written: false,
			started: Instant::now(),
			last_update: 0,
		})
	}

	/// Writes the updates a frame ran (taken from `samples`); the updates of the settle are not written.
	pub fn record_frame(
		&mut self,
		samples: &mut FlagSamples,
	) {
		let mut text = String::new();
		if !self.header_written {
			text.push_str(&header_line(&self.header));
			text.push('\n');
			self.header_written = true;
		}
		let wall_ms = self.started.elapsed().as_millis() as u64;
		for sample in samples.waiting.drain(..) {
			let Some(script_update) = sample.update.checked_sub(self.header.settle + 1) else {
				continue;
			};
			text.push_str(&update_line(&self.header, &sample, script_update, wall_ms));
			text.push('\n');
			self.last_update = sample.update;
		}
		self.write_once(&text);
	}

	/// Ends the file with its last line.
	pub fn finish(&mut self) {
		let mut text = end_line(&self.header, self.last_update);
		text.push('\n');
		self.write_once(&text);
		self.file = None;
	}

	/// Hands the text to the operating system in one write. A failure is told once and stops the log; the game goes on.
	fn write_once(
		&mut self,
		text: &str,
	) {
		let Some(file) = self.file.as_mut() else {
			return;
		};
		if let Err(why) = file.write_all(text.as_bytes()) {
			eprintln!("WARNING: the flag log stopped: {why}");
			self.file = None;
		}
	}
}
