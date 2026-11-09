//! The frame trace (`--frame-trace FILE`): one line per pass of the frame loop with the time since the last pass, the updates the pass owed,
//! the place the camera had when the picture was made, the place the camera was given afterwards, and a note from the game beside the
//! window. It exists to measure how smoothly the camera follows a walking player, and costs nothing when it is not asked for.
//!
//! The file is JSON lines: a header line `{"format":"pzr-frame-trace/1"}`, then one `frame` line per pass, then nothing more.

use std::path::PathBuf;
use std::time::Duration;

use serde_json::json;

use pz_render_shared::projection::FollowedPosition;

const TRACE_FORMAT: &str = "pzr-frame-trace/1";
const MILLIS_PER_SECOND: f64 = 1000.0;

/// The camera numbers of a pass (`CameraFrame`) and the pointer that moved them, for measuring the pan against the stock's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraSample {
	/// The offsets the picture was asked for with.
	pub offsets: (i32, i32),
	/// The pan the pass computed.
	pub pan: (i32, i32),
	/// The reported zoom.
	pub zoom: f32,
	/// The pointer pair the camera and the aim read (camera P10), in window pixels.
	pub mouse: (f32, f32),
	/// The right mouse button is down.
	pub right_button: bool,
	/// The aim input the camera sampled: the aim key, or the right button after its delay (camera P3a).
	pub aim_input: bool,
}

/// What one pass of the loop did.
#[derive(Debug, Clone)]
pub struct FrameSample {
	/// Time since the run began, at the start of the pass.
	pub at: Duration,
	/// Time since the start of the previous pass.
	pub elapsed: Duration,
	/// Updates of the 60 per second clock this pass owed.
	pub ticks_due: u32,
	/// Where the camera looked when this pass made its picture.
	pub shown: FollowedPosition,
	/// Where the camera looks after the game beside the window had its say.
	pub followed: FollowedPosition,
	/// Where the camera looked for the picture on the screen at the end of the pass: the request the scene thread answered last.
	pub picture: Option<FollowedPosition>,
	/// A new picture was composed in this pass.
	pub drew: bool,
	/// A picture was put on the window in this pass.
	pub presented: bool,
	/// What the game beside the window wants in the trace (the session's clock, for one).
	pub note: Option<String>,
	/// The stock camera's numbers of the pass.
	pub camera: CameraSample,
}

/// The samples of a run, written when it ends.
#[derive(Debug)]
pub struct FrameTrace {
	path: PathBuf,
	samples: Vec<FrameSample>,
}

impl FrameTrace {
	/// A trace that will be written to `path`.
	pub fn new(path: PathBuf) -> FrameTrace {
		FrameTrace {
			path,
			samples: Vec::new(),
		}
	}

	/// Adds the pass that just ended.
	pub fn record(
		&mut self,
		sample: FrameSample,
	) {
		self.samples.push(sample);
	}

	/// Writes the file.
	pub fn write(&self) -> Result<(), String> {
		let mut text = format!("{}\n", json!({ "format": TRACE_FORMAT }));
		for (index, sample) in self.samples.iter().enumerate() {
			text.push_str(&sample_line(index, sample));
			text.push('\n');
		}
		std::fs::write(&self.path, text)
			.map_err(|why| format!("cannot write {}: {why}", self.path.display()))
	}
}

fn sample_line(
	index: usize,
	sample: &FrameSample,
) -> String {
	json!({
		"kind": "frame",
		"index": index,
		"at_ms": sample.at.as_secs_f64() * MILLIS_PER_SECOND,
		"dt_ms": sample.elapsed.as_secs_f64() * MILLIS_PER_SECOND,
		"ticks_due": sample.ticks_due,
		"shown": [sample.shown.x, sample.shown.y, sample.shown.level],
		"followed": [sample.followed.x, sample.followed.y, sample.followed.level],
		"picture": sample.picture.map(|at| [at.x, at.y, at.level]),
		"drew": sample.drew,
		"presented": sample.presented,
		"note": sample.note,
		"offsets": [sample.camera.offsets.0, sample.camera.offsets.1],
		"pan": [sample.camera.pan.0, sample.camera.pan.1],
		"zoom": sample.camera.zoom,
		"mouse": [sample.camera.mouse.0, sample.camera.mouse.1],
		"right_button": sample.camera.right_button,
		"aim_input": sample.camera.aim_input,
	})
	.to_string()
}

/// How far a followed place moved from one frame to the next, over a run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepStatistics {
	/// Steps measured (one less than the places).
	pub steps: usize,
	/// Mean step in squares.
	pub mean: f64,
	/// Standard deviation of the step in squares.
	pub standard_deviation: f64,
	/// Smallest step.
	pub min: f64,
	/// Largest step.
	pub max: f64,
}

/// The statistics of the distances between consecutive places (in squares of the world). None with fewer than two places.
pub fn step_statistics(places: &[(f64, f64)]) -> Option<StepStatistics> {
	let steps: Vec<f64> = places
		.windows(2)
		.map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1))
		.collect();
	if steps.is_empty() {
		return None;
	}
	let count = steps.len() as f64;
	let mean = steps.iter().sum::<f64>() / count;
	let variance = steps.iter().map(|step| (step - mean).powi(2)).sum::<f64>() / count;
	Some(StepStatistics {
		steps: steps.len(),
		mean,
		standard_deviation: variance.sqrt(),
		min: steps.iter().copied().fold(f64::INFINITY, f64::min),
		max: steps.iter().copied().fold(0.0, f64::max),
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn even_steps_have_no_spread() {
		let places: Vec<(f64, f64)> = (0..10).map(|i| (f64::from(i) * 0.5, 0.0)).collect();
		let stats = step_statistics(&places).expect("nine steps");
		assert_eq!(stats.steps, 9);
		assert!((stats.mean - 0.5).abs() < 1e-12);
		assert!(stats.standard_deviation < 1e-12);
		assert_eq!((stats.min, stats.max), (0.5, 0.5));
	}

	#[test]
	fn uneven_steps_show_their_spread() {
		let stats = step_statistics(&[(0.0, 0.0), (1.0, 0.0), (1.0, 3.0)]).expect("two steps");
		assert!((stats.mean - 2.0).abs() < 1e-12);
		assert!((stats.standard_deviation - 1.0).abs() < 1e-12);
		assert_eq!((stats.min, stats.max), (1.0, 3.0));
	}

	#[test]
	fn one_place_has_no_step() {
		assert_eq!(step_statistics(&[(0.0, 0.0)]), None);
	}
}
