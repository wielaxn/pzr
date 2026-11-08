//! What a run did, for the smoke test's report, and the timing constants of the loop.

use std::time::{Duration, Instant};

use pz_render_shared::output::{Picture, sha256_hex, write_png_file};

use crate::logic::options::Options;

pub const WINDOW_TITLE: &str = "pzr";
pub const LOADING_TITLE: &str = "pzr: loading the world";
/// When the display does not pace the frames, they are held to this length (60 per second).
pub const UNPACED_FRAME: Duration = Duration::from_nanos(16_666_667);
/// How long to rest when the window cannot be drawn to (minimised).
pub const SKIPPED_FRAME_REST: Duration = Duration::from_millis(50);
/// How long an idle window waits for an event before it looks at the clock and the sound again (one update).
pub const IDLE_REST: Duration = Duration::from_nanos(16_666_667);
/// How long a window that waits for the scene thread rests between looks at its messages.
pub const SETTLE_POLL: Duration = Duration::from_millis(2);
/// How long a run that has to end on an exact picture (a capture or a report was asked for) waits for the scene thread.
pub const SETTLE_TIMEOUT: Duration = Duration::from_secs(120);

/// What a run did, for the smoke test's report.
#[derive(Debug, Default)]
pub struct RunSummary {
	pub frames_presented: u64,
	pub frames_drawn: u64,
	/// Total time spent putting new pictures together from the canvas, in seconds.
	pub draw_seconds: f64,
	/// The canvases the scene thread drew.
	pub canvases_drawn: u64,
	/// Of those, the canvases drawn whole (the others drew again the part of the held canvas that changed).
	pub whole_canvases_drawn: u64,
	/// With `--check-exact`: the answers compared with the exact picture of their camera, and how many differed in any pixel.
	pub frames_checked: u64,
	pub frames_inexact: u64,
	pub ticks: u64,
	pub window_size: (u32, u32),
	pub zoom: f64,
	/// Where the camera looked at the end: x and y in tiles, and the level.
	pub camera: [f64; 3],
	pub shot: String,
	/// The name of the view that drew.
	pub renderer: String,
	pub adapter: String,
	pub backend: String,
	pub software: bool,
	pub video_driver: String,
	pub surface_format: String,
	pub present_mode: String,
	/// SHA-256 of the RGBA bytes of the captured picture.
	pub captured_rgba_sha256: Option<String>,
	/// The audio mode that was asked for (`off`, `nosound`, ...).
	pub audio_asked: String,
	/// The backend that ran (`Silent`, `Fmod`, ...).
	pub audio_backend: String,
	/// Why the backend is quieter than asked, and other audio notes.
	pub audio_notes: Vec<String>,
	/// Sound banks the backend loaded.
	pub audio_banks_loaded: usize,
	/// What the single-player game or the server session did, when the client plays.
	pub play: Option<serde_json::Value>,
}

impl RunSummary {
	/// The report the smoke test reads (`--report`).
	pub fn to_json(&self) -> serde_json::Value {
		serde_json::json!({
			"frames_presented": self.frames_presented,
			"frames_drawn": self.frames_drawn,
			"draw_seconds": self.draw_seconds,
			"canvases_drawn": self.canvases_drawn,
			"whole_canvases_drawn": self.whole_canvases_drawn,
			"frames_checked": self.frames_checked,
			"frames_inexact": self.frames_inexact,
			"ticks": self.ticks,
			"window_size": [self.window_size.0, self.window_size.1],
			"zoom": self.zoom,
			"camera": self.camera,
			"shot": self.shot,
			"renderer": self.renderer,
			"adapter": self.adapter,
			"backend": self.backend,
			"software": self.software,
			"video_driver": self.video_driver,
			"surface_format": self.surface_format,
			"present_mode": self.present_mode,
			"captured_rgba_sha256": self.captured_rgba_sha256,
			"audio_asked": self.audio_asked,
			"audio_backend": self.audio_backend,
			"audio_notes": self.audio_notes,
			"audio_banks_loaded": self.audio_banks_loaded,
			"play": self.play,
		})
	}
}

/// True once a run that waits for the scene thread has waited [`SETTLE_TIMEOUT`].
pub fn gave_up_waiting(started: &mut Option<Instant>) -> bool {
	started.get_or_insert_with(Instant::now).elapsed() > SETTLE_TIMEOUT
}

pub fn reaches_frame_limit(
	options: &Options,
	frames_shown_after_this: u64,
) -> bool {
	options.frames > 0 && frames_shown_after_this >= options.frames
}

pub fn hold_frame_rate(frame_started: Instant) {
	if let Some(rest) = UNPACED_FRAME.checked_sub(frame_started.elapsed()) {
		std::thread::sleep(rest);
	}
}

pub fn handle_capture(
	options: &Options,
	captured: &Picture,
	summary: &mut RunSummary,
) -> Result<(), String> {
	summary.captured_rgba_sha256 = Some(sha256_hex(&captured.rgba));
	if let Some(path) = &options.capture {
		write_png_file(path, &captured.to_png()?)?;
	}
	Ok(())
}

/// Writes the run's report where `--report` says, when it says.
pub fn write_report(
	options: &Options,
	summary: &RunSummary,
) -> Result<(), String> {
	let Some(path) = &options.report else {
		return Ok(());
	};
	let text = serde_json::to_string_pretty(&summary.to_json()).map_err(|e| e.to_string())?;
	std::fs::write(path, text + "\n").map_err(|e| format!("cannot write {}: {e}", path.display()))
}
