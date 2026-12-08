//! What `pzr record` writes while a session is played: the start state of the cache folder, the header, and one line for each frame.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use pz_render_window::play::PlayInput;
use pz_render_ui::HostEvent;

use super::recording::{CameraNumbers, DRIVER_FILE, EVENTS_FILE, FrameLine, Header, START_FOLDER, frame_line, header_line};

/// The folders of the cache folder that are not copied as the start state: the saves, the logs and the other recordings are not the session's input.
const NOT_COPIED: [&str; 7] = ["Saves", "Logs", "Recordings", "Workshop", "mods", "db", "backups"];
/// A file larger than this is not copied.
const LARGEST_COPIED_FILE: u64 = 5 * 1024 * 1024;
/// The most the start state may take.
const LARGEST_START_STATE: u64 = 64 * 1024 * 1024;

// pzr:ext D1558 `pzr record` writes the session as events with frame times (see HostInput::start_event_log); the stock has no recorder
/// Writes a recording. A frame is made of several calls (the events, the camera, the frame's time and observation, the game's steps) and is written when the
/// next frame begins, or at [`Recorder::finish`].
pub struct Recorder {
	folder: PathBuf,
	out: BufWriter<File>,
	next: Option<FrameLine>,
	previous: Option<FrameLine>,
	frames: u64,
}

impl Recorder {
	/// Starts a recording in `folder` (made if it is missing): copies the start state of `cache_dir` beside it (and the menu driver script, when one runs) and writes the header.
	pub fn start(folder: &Path, cache_dir: &Path, header: &Header, driver_script: Option<&Path>) -> Result<Recorder, String> {
		std::fs::create_dir_all(folder).map_err(|why| format!("{}: {why}", folder.display()))?;
		let mut copied = 0;
		copy_start_state(cache_dir, &folder.join(START_FOLDER), &mut copied)?;
		if let Some(script) = driver_script {
			std::fs::copy(script, folder.join(START_FOLDER).join(DRIVER_FILE)).map_err(|why| format!("{}: {why}", script.display()))?;
		}
		let file = File::create(folder.join(EVENTS_FILE)).map_err(|why| format!("{}: {why}", folder.join(EVENTS_FILE).display()))?;
		let mut out = BufWriter::new(file);
		writeln!(out, "{}", header_line(header)).map_err(|why| why.to_string())?;
		Ok(Recorder { folder: folder.to_owned(), out, next: None, previous: None, frames: 0 })
	}

	/// Where the recording is.
	pub fn folder(&self) -> &Path {
		&self.folder
	}

	/// A frame begins with the events the host made before it; the frame before's lines are written.
	pub fn begin_frame(&mut self, events: Vec<HostEvent>, plays_of_the_frame_before: Vec<PlayInput>) {
		if let Some(mut finished) = self.next.take() {
			finished.plays = plays_of_the_frame_before;
			self.write(finished);
		}
		self.frames += 1;
		self.next = Some(FrameLine {
			frame: self.frames,
			ms: 0.0,
			window: (0, 0),
			camera: None,
			events,
			plays: Vec::new(),
			observation: String::new(),
		});
	}

	/// The camera the interface was given this frame.
	pub fn camera(&mut self, camera: CameraNumbers) {
		if let Some(frame) = &mut self.next {
			frame.camera = Some(camera);
		}
	}

	/// The time and window the interface frame ran with, and what was observed after it.
	pub fn ran(&mut self, ms: f64, window: (u32, u32), observation: String) {
		if let Some(frame) = &mut self.next {
			frame.ms = ms;
			frame.window = window;
			frame.observation = observation;
		}
	}

	/// Writes the last frame and flushes the file.
	pub fn finish(&mut self, plays_of_the_last_frame: Vec<PlayInput>) {
		if let Some(mut last) = self.next.take() {
			last.plays = plays_of_the_last_frame;
			self.write(last);
		}
		let _ = self.out.flush();
	}

	fn write(&mut self, frame: FrameLine) {
		let line = frame_line(&frame, self.previous.as_ref());
		if writeln!(self.out, "{line}").is_err() {
			eprintln!("record: a line could not be written");
		}
		self.previous = Some(frame);
		if self.frames % FLUSH_EVERY == 0 {
			let _ = self.out.flush();
		}
	}
}

/// How many frames pass between two flushes of the file, so that a crash loses little.
const FLUSH_EVERY: u64 = 120;

fn copy_start_state(from: &Path, to: &Path, copied: &mut u64) -> Result<(), String> {
	std::fs::create_dir_all(to).map_err(|why| format!("{}: {why}", to.display()))?;
	let Ok(entries) = std::fs::read_dir(from) else { return Ok(()) };
	for entry in entries.flatten() {
		let name = entry.file_name();
		let name_text = name.to_string_lossy();
		let Ok(kind) = entry.file_type() else { continue };
		if kind.is_dir() {
			if !NOT_COPIED.contains(&name_text.as_ref()) {
				copy_start_state(&entry.path(), &to.join(&name), copied)?;
			}
		} else if kind.is_file() {
			let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
			if size <= LARGEST_COPIED_FILE && *copied + size <= LARGEST_START_STATE {
				std::fs::copy(entry.path(), to.join(&name)).map_err(|why| format!("{}: {why}", entry.path().display()))?;
				*copied += size;
			}
		}
	}
	Ok(())
}
