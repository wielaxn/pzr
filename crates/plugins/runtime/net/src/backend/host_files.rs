//! The two files a server host writes for its owner: the event log (one JSON line per event) and the report (the counters, rewritten).

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::Value;

use crate::backend::json_report::{event_line, stats_report};
use crate::ecs::host::ServerHost;

/// The event log of a host: every event the host has, as a line with the time since the log was opened. Does nothing without a path.
pub struct EventLog {
	file: Option<File>,
	begun: Instant,
}

impl EventLog {
	/// Opens (creates) the file at `path`, if there is a path.
	pub fn open(path: Option<&Path>) -> Result<EventLog, String> {
		let file = path
			.map(|path| File::create(path).map_err(|why| format!("{}: {why}", path.display())))
			.transpose()?;
		Ok(EventLog {
			file,
			begun: Instant::now(),
		})
	}

	/// Takes the events the host has and writes them down (they are taken from the host even when there is no file).
	pub fn write_pending(
		&mut self,
		host: &mut ServerHost,
	) {
		while let Some(event) = host.pop_event() {
			if let Some(file) = self.file.as_mut() {
				let line = event_line(self.begun.elapsed().as_millis() as u64, &event);
				let _ = writeln!(file, "{line}");
			}
		}
	}
}

/// The report file of a host. Does nothing without a path.
pub struct ReportFile {
	path: Option<PathBuf>,
	begun: Instant,
}

impl ReportFile {
	pub fn new(path: Option<PathBuf>) -> ReportFile {
		ReportFile {
			path,
			begun: Instant::now(),
		}
	}

	/// Writes the host's counters with the fields of `extra` (an object) added, next to the file and renamed over it, so a reader never
	/// sees half a report.
	pub fn write(
		&self,
		host: &ServerHost,
		extra: Value,
	) -> Result<(), String> {
		let Some(path) = &self.path else {
			return Ok(());
		};
		let mut report = stats_report(
			&host.stats(),
			host.client_count(),
			self.begun.elapsed().as_millis() as u64,
		);
		if let (Some(map), Value::Object(extra)) = (report.as_object_mut(), extra) {
			map.extend(extra);
		}
		write_atomically(path, &report).map_err(|why| format!("{}: {why}", path.display()))
	}
}

fn write_atomically(
	path: &Path,
	value: &Value,
) -> io::Result<()> {
	let text = serde_json::to_string_pretty(value).map_err(io::Error::other)?;
	let scratch = path.with_extension("tmp");
	std::fs::write(&scratch, text)?;
	std::fs::rename(scratch, path)
}
