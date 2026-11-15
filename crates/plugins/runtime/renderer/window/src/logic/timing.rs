//! The client's timing log (`--timing FILE`): one line per loop pass in the profiler format of docs/dev/tool-formats.md
//! section 5 (`pzr-profile/1`), with a header that carries the start-up steps and a summary line.
//!
//! A pass that drew a new picture is a `frame` line whose `passes` are the steps of building and drawing it; a pass that
//! only showed the old picture again (or waited) has `"drew": false`. The summary gives the first picture's time and
//! the statistics of the steps over the passes that drew.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use pz_render_shared::stopwatch::Lap;

use crate::logic::answer_timing::AnswerTiming;

const PROFILE_FORMAT: &str = "pzr-profile/1";
const NANOS_PER_MILLI: f64 = 1_000_000.0;
/// The step of a loop pass spent waiting for events: not work, so a pass's duration leaves it out.
pub const WAIT_STEP: &str = "wait for events";

/// One pass of the main loop.
struct Pass {
	start: Duration,
	duration: Duration,
	steps: Vec<Lap>,
	drew: bool,
}

/// Collects the passes of a run and writes them when it ends.
pub struct TimingLog {
	path: PathBuf,
	run_started: Instant,
	startup: Vec<Lap>,
	/// The steps of loading the world and the packs on the scene thread.
	scene_loading: Vec<Lap>,
	passes: Vec<Pass>,
	/// The steps of each canvas the scene thread drew, and the times it took to confirm a canvas.
	canvas_builds: Vec<Vec<Lap>>,
	canvas_checks: Vec<Duration>,
	/// How long the scene thread took to answer each request: a check that held, or a check that failed and the canvas drawn after it.
	answers: Vec<Duration>,
	/// The steps of every check of the canvas against the exact picture of the newest camera, whether it held or not.
	check_steps: Vec<Vec<Lap>>,
	/// Where the wall-clock time of each answer went, from the ask to the sending.
	answer_timings: Vec<AnswerTiming>,
	/// The time of each check stage that its steps do not cover.
	check_unlapped: Vec<Duration>,
}

impl TimingLog {
	/// A log that will be written to `path`. `run_started` is when the process began its work.
	pub fn new(
		path: PathBuf,
		run_started: Instant,
		startup: Vec<Lap>,
	) -> TimingLog {
		TimingLog {
			path,
			run_started,
			startup,
			scene_loading: Vec::new(),
			passes: Vec::new(),
			canvas_builds: Vec::new(),
			canvas_checks: Vec::new(),
			answers: Vec::new(),
			check_steps: Vec::new(),
			answer_timings: Vec::new(),
			check_unlapped: Vec::new(),
		}
	}

	/// The scene thread finished a loading step: the world and the packs, and later the release of free memory after the first picture.
	pub fn scene_loaded(
		&mut self,
		steps: Vec<Lap>,
	) {
		self.scene_loading.extend(steps);
	}

	/// The scene thread drew a canvas in these steps.
	pub fn canvas_built(
		&mut self,
		steps: Vec<Lap>,
		answer: Duration,
		check_steps: Vec<Lap>,
		timing: AnswerTiming,
	) {
		self.canvas_builds.push(steps);
		self.answers.push(answer);
		self.note_answer(check_steps, timing);
	}

	/// The scene thread confirmed that the canvas holds what an exact picture of the newest camera would, in `check`.
	pub fn canvas_checked(
		&mut self,
		check: Duration,
		steps: Vec<Lap>,
		timing: AnswerTiming,
	) {
		self.canvas_checks.push(check);
		self.answers.push(check);
		self.note_answer(steps, timing);
	}

	/// What every answer has: the steps of its check and where its wall-clock time went.
	fn note_answer(
		&mut self,
		check_steps: Vec<Lap>,
		timing: AnswerTiming,
	) {
		let lapped: Duration = check_steps.iter().map(|lap| lap.duration).sum();
		self.check_unlapped.push(timing.stages[0].saturating_sub(lapped));
		self.check_steps.push(check_steps);
		self.answer_timings.push(timing);
	}

	/// Records a pass that began at `started` and ended now.
	pub fn pass(
		&mut self,
		started: Instant,
		steps: Vec<Lap>,
		drew: bool,
	) {
		let waited: Duration =
			steps.iter().filter(|lap| lap.name == WAIT_STEP).map(|lap| lap.duration).sum();
		self.passes.push(Pass {
			start: started.duration_since(self.run_started),
			duration: started.elapsed().saturating_sub(waited),
			steps,
			drew,
		});
	}

	/// Writes the header, a line per pass and the summary.
	pub fn write(&self) -> Result<(), String> {
		let mut lines = vec![self.header().to_string()];
		lines.extend(self.passes.iter().enumerate().map(frame_line));
		lines.push(self.summary().to_string());
		std::fs::write(&self.path, lines.join("\n") + "\n")
			.map_err(|e| format!("cannot write {}: {e}", self.path.display()))
	}

	fn header(&self) -> Value {
		json!({
			"format": PROFILE_FORMAT,
			"kind": "header",
			"producer": "pzr",
			"build": if cfg!(debug_assertions) { "debug" } else { "release" },
			"level": "phase",
			"startup": steps_json(&self.startup),
			"scene_loading": steps_json(&self.scene_loading),
			"load_average_1m": load_average(),
			"started_ms": unix_millis(),
		})
	}

	fn summary(&self) -> Value {
		let drawn: Vec<&Pass> = self.passes.iter().filter(|p| p.drew).collect();
		let idle: Vec<&Pass> = self.passes.iter().filter(|p| !p.drew).collect();
		json!({
			"kind": "summary",
			"frames": self.passes.len(),
			"drawn": drawn.len(),
			"startup_ms": millis(self.startup.iter().map(|l| l.duration).sum()),
			"first_picture_ms": drawn.first().map(|p| millis(p.start + p.duration)),
			"first_draw_ms": drawn.first().map(|p| millis(p.duration)),
			"drawn_ms": duration_stats(drawn.iter().skip(1).map(|p| p.duration)),
			"idle_ms": duration_stats(idle.iter().map(|p| p.duration)),
			"systems": step_stats(&drawn),
			"canvas_builds": canvas_stats(&self.canvas_builds),
			"canvas_checks_ms": duration_stats(self.canvas_checks.iter().copied()),
			"answers_ms": duration_stats(self.answers.iter().copied()),
			"check_steps": canvas_stats(&self.check_steps)["steps"],
			"answer_parts_ms": answer_parts(&self.answer_timings),
			"check_unlapped_ms": duration_stats(self.check_unlapped.iter().copied()),
		})
	}
}

fn frame_line((number, pass): (usize, &Pass)) -> String {
	json!({
		"kind": "frame",
		"n": number,
		"start_ns": pass.start.as_nanos() as u64,
		"dur_ns": pass.duration.as_nanos() as u64,
		"drew": pass.drew,
		"passes": steps_json(&pass.steps),
	})
	.to_string()
}

fn steps_json(steps: &[Lap]) -> Value {
	steps
		.iter()
		.map(|lap| json!({"name": lap.name, "dur_ns": lap.duration.as_nanos() as u64}))
		.collect()
}

/// Per step name: calls, total and mean over the drawn passes after the first (the first one pays for loading).
fn step_stats(drawn: &[&Pass]) -> Value {
	let mut by_name: BTreeMap<&str, Vec<Duration>> = BTreeMap::new();
	for pass in drawn.iter().skip(1) {
		for lap in pass.steps.iter().filter(|lap| lap.name != WAIT_STEP) {
			by_name.entry(lap.name).or_default().push(lap.duration);
		}
	}
	by_name
		.into_iter()
		.map(|(name, durations)| {
			let mut stats = duration_stats(durations.iter().copied());
			stats["name"] = json!(name);
			stats
		})
		.collect()
}

/// The canvases the scene thread drew: how many, and per step the statistics over all of them.
fn canvas_stats(builds: &[Vec<Lap>]) -> Value {
	let mut by_name: BTreeMap<&str, Vec<Duration>> = BTreeMap::new();
	for lap in builds.iter().flatten() {
		by_name.entry(lap.name).or_default().push(lap.duration);
	}
	let totals = builds.iter().map(|laps| laps.iter().map(|l| l.duration).sum());
	let steps: Value = by_name
		.into_iter()
		.map(|(name, durations)| {
			let mut stats = duration_stats(durations.iter().copied());
			stats["name"] = json!(name);
			stats
		})
		.collect();
	json!({"count": builds.len(), "total_ms": duration_stats(totals), "steps": steps})
}

/// Per part of an answer, the statistics over every answer, with the whole, and how much of it no part covers.
fn answer_parts(timings: &[AnswerTiming]) -> Value {
	let mut parts: Vec<Value> = Vec::new();
	let names = AnswerTiming::default().named_parts();
	for (at, (name, _)) in names.iter().enumerate() {
		let mut stats = duration_stats(timings.iter().map(|timing| timing.named_parts()[at].1));
		stats["name"] = json!(name);
		parts.push(stats);
	}
	let mut whole = duration_stats(timings.iter().map(|timing| timing.total));
	whole["name"] = json!("total");
	parts.push(whole);
	let unaccounted = timings.iter().map(AnswerTiming::unaccounted_share);
	let mean_unaccounted = unaccounted.sum::<f64>() / timings.len().max(1) as f64;
	json!({"parts": parts, "unaccounted_share_mean": mean_unaccounted})
}

fn duration_stats(durations: impl Iterator<Item = Duration>) -> Value {
	let mut sorted: Vec<Duration> = durations.collect();
	sorted.sort();
	if sorted.is_empty() {
		return json!({"calls": 0});
	}
	let total: Duration = sorted.iter().sum();
	let at = |fraction: f64| sorted[((sorted.len() - 1) as f64 * fraction).round() as usize];
	json!({
		"calls": sorted.len(),
		"mean": millis(total / sorted.len() as u32),
		"p50": millis(at(0.5)),
		"p90": millis(at(0.9)),
		"p95": millis(at(0.95)),
		"max": millis(*sorted.last().expect("not empty")),
	})
}

fn millis(duration: Duration) -> f64 {
	(duration.as_nanos() as f64 / NANOS_PER_MILLI * 1000.0).round() / 1000.0
}

fn unix_millis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map_or(0, |d| d.as_millis() as u64)
}

/// The machine's one-minute load average, so a reader can tell a loaded run from a quiet one.
fn load_average() -> Option<f64> {
	let text = std::fs::read_to_string("/proc/loadavg").ok()?;
	text.split_whitespace().next()?.parse().ok()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn lap(
		name: &'static str,
		millis: u64,
	) -> Lap {
		Lap {
			name,
			duration: Duration::from_millis(millis),
		}
	}

	#[test]
	fn the_summary_separates_the_first_picture_from_the_later_ones() {
		let started = Instant::now();
		let mut log = TimingLog::new(PathBuf::new(), started, vec![lap("world", 100)]);
		log.pass(started, vec![lap("build", 700)], true);
		log.pass(started, vec![lap("build", 10)], true);
		log.pass(started, vec![lap("build", 30)], true);
		log.pass(started, vec![], false);
		let summary = log.summary();
		assert_eq!(summary["drawn"], 3);
		assert_eq!(summary["frames"], 4);
		let build = &summary["systems"][0];
		assert_eq!(build["name"], "build");
		assert_eq!(build["calls"], 2);
		assert_eq!(build["mean"], 20.0);
	}

	#[test]
	fn an_empty_set_has_no_statistics() {
		assert_eq!(duration_stats(std::iter::empty()), json!({"calls": 0}));
	}
}
