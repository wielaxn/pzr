//! The measuring harness shared by the benchmark targets (each includes this file with `#[path]`): warm-up, repeated samples, quantiles
//! and the table rows. A sample is one tick, or the mean of a small batch of ticks when a tick is too short for the clock.
//!
//! Modes: the default (full) and `--quick` (or `PZ_BENCH_QUICK=1`), which uses small budgets and a smaller grid and finishes each target in
//! well under a minute. Cargo passes `--bench` to every bench target; other arguments are ignored.

// each target uses a part of it
#![allow(dead_code)]

use std::time::{Duration, Instant};

use crate::synthetic::spin;

/// The samples taken at most per case.
const MAX_SAMPLES_FULL: usize = 3_000;
const MAX_SAMPLES_QUICK: usize = 200;
/// The time spent on samples of one case, at most (more samples are taken only until this is used up).
const SAMPLE_TIME_FULL: Duration = Duration::from_millis(400);
const SAMPLE_TIME_QUICK: Duration = Duration::from_millis(40);
/// The warm-up before the samples of a case.
const WARMUP_FULL: Duration = Duration::from_millis(100);
const WARMUP_QUICK: Duration = Duration::from_millis(10);
/// A case that is slower than the budget still gets this many samples.
const MIN_SAMPLES: usize = 5;
/// A tick shorter than this is timed in batches, so that the clock's own cost (about 25 ns) stays small.
const BATCH_TARGET: Duration = Duration::from_micros(10);
/// A tick of a stage list with a pause between ticks, as a 60 Hz loop leaves the worker threads idle (docs/design/ecs.md 11.3).
pub const COLD_PAUSE: Duration = Duration::from_millis(16);
/// Cases with a pause take fewer samples, because every sample costs the pause.
const COLD_SAMPLES_FULL: usize = 120;
const COLD_SAMPLES_QUICK: usize = 12;

/// Whether the short run was asked for.
pub fn quick() -> bool {
	std::env::args().any(|a| a == "--quick") || std::env::var_os("PZ_BENCH_QUICK").is_some()
}

/// Whether the group called `name` is to run: all of them, or the one named after `--only` (for example `--only plan_shape`).
pub fn wanted(name: &str) -> bool {
	let mut args = std::env::args();
	while let Some(arg) = args.next() {
		if arg == "--only" {
			return args.next().is_some_and(|only| only == name);
		}
	}
	true
}

/// The three load averages of the machine, for the header of every group (docs/performance/ecs-benchmarks.md, fairness).
pub fn load_average() -> String {
	std::fs::read_to_string("/proc/loadavg")
		.map(|text| text.split_whitespace().take(3).collect::<Vec<_>>().join(" "))
		.unwrap_or_else(|_| "unknown".to_owned())
}

/// Times in nanoseconds.
#[derive(Clone, Debug)]
pub struct Summary {
	/// Samples taken.
	pub n: usize,
	/// Ticks per sample.
	pub batch: usize,
	pub min: f64,
	pub q1: f64,
	pub p50: f64,
	pub q3: f64,
	pub p99: f64,
	pub p999: f64,
	pub max: f64,
}

/// Nearest-rank quantile of sorted values; none when there are too few values for the quantile to mean anything.
fn quantile(
	sorted: &[f64],
	fraction: f64,
) -> Option<f64> {
	let needed = (1.0 / (1.0 - fraction)).ceil() as usize;
	if fraction > 0.9 && sorted.len() < needed {
		return None;
	}
	let rank = (fraction * sorted.len() as f64).ceil() as usize;
	Some(sorted[rank.clamp(1, sorted.len()) - 1])
}

impl Summary {
	pub fn from_samples(
		mut samples: Vec<f64>,
		batch: usize,
	) -> Self {
		samples.sort_by(|a, b| a.partial_cmp(b).expect("times are numbers"));
		let at = |fraction: f64| quantile(&samples, fraction).unwrap_or(f64::NAN);
		Self {
			n: samples.len(),
			batch,
			min: samples[0],
			q1: at(0.25),
			p50: at(0.5),
			q3: at(0.75),
			p99: at(0.99),
			p999: at(0.999),
			max: samples[samples.len() - 1],
		}
	}
}

/// Runs `work` as a case: warm-up, then samples. `pause` is the idle time left before every sample (a cold pool).
pub fn measure(
	mut work: impl FnMut(),
	pause: Option<Duration>,
) -> Summary {
	let quick = quick();
	let warmup = if quick {
		WARMUP_QUICK
	} else {
		WARMUP_FULL
	};
	let started = Instant::now();
	let mut warm_ticks = 0u32;
	while started.elapsed() < warmup || warm_ticks < 3 {
		work();
		warm_ticks += 1;
		if pause.is_some() && warm_ticks >= 5 {
			break;
		}
	}
	let per_tick = started.elapsed() / warm_ticks;
	let batch = match pause {
		Some(_) => 1,
		None => (BATCH_TARGET.as_nanos() / per_tick.as_nanos().max(1)).clamp(1, 10_000) as usize,
	};
	let (max_samples, budget) = match (pause.is_some(), quick) {
		(true, true) => (COLD_SAMPLES_QUICK, Duration::MAX),
		(true, false) => (COLD_SAMPLES_FULL, Duration::MAX),
		(false, true) => (MAX_SAMPLES_QUICK, SAMPLE_TIME_QUICK),
		(false, false) => (MAX_SAMPLES_FULL, SAMPLE_TIME_FULL),
	};
	let mut samples = Vec::with_capacity(max_samples);
	let sampling = Instant::now();
	while samples.len() < max_samples
		&& (sampling.elapsed() < budget || samples.len() < MIN_SAMPLES)
	{
		if let Some(pause) = pause {
			std::thread::sleep(pause);
		}
		let started = Instant::now();
		for _ in 0..batch {
			work();
		}
		samples.push(started.elapsed().as_nanos() as f64 / batch as f64);
	}
	Summary::from_samples(samples, batch)
}

/// A time with the unit that suits it.
pub fn show(ns: f64) -> String {
	if ns.is_nan() {
		"-".to_owned()
	} else if ns < 1_000.0 {
		format!("{ns:.0} ns")
	} else if ns < 1_000_000.0 {
		format!("{:.2} us", ns / 1_000.0)
	} else {
		format!("{:.2} ms", ns / 1_000_000.0)
	}
}

/// The header of a group of rows, with the load of the machine at its start.
pub fn group_header(title: &str) {
	println!();
	println!("### {title}");
	println!(
		"(load average at start: {}; mode: {})",
		load_average(),
		if quick() {
			"quick"
		} else {
			"full"
		}
	);
	println!();
	println!("| case | p50 | q1 to q3 | p99 | p99.9 | samples x ticks |");
	println!("|---|---:|---:|---:|---:|---:|");
}

/// One row of the table of a group.
pub fn row(
	label: &str,
	s: &Summary,
) {
	println!(
		"| {label} | {} | {} to {} | {} | {} | {} x {} |",
		show(s.p50),
		show(s.q1),
		show(s.q3),
		show(s.p99),
		show(s.p999),
		s.n,
		s.batch
	);
}

/// A gate of the plan: a measured value, the limit and the verdict (printed PASS or FAIL).
pub struct Gate {
	pub name: String,
	pub value: String,
	pub limit: String,
	pub pass: bool,
}

/// The gates of a run, printed together at its end.
#[derive(Default)]
pub struct Gates(pub Vec<Gate>);

impl Gates {
	/// A value that must stay at or below `limit` (both in nanoseconds).
	pub fn at_most_ns(
		&mut self,
		name: &str,
		value: f64,
		limit: f64,
	) {
		self.0.push(Gate {
			name: name.to_owned(),
			value: show(value),
			limit: format!("at most {}", show(limit)),
			pass: value <= limit,
		});
	}

	/// A yes or no gate with its evidence.
	pub fn check(
		&mut self,
		name: &str,
		evidence: String,
		limit: &str,
		pass: bool,
	) {
		self.0.push(Gate {
			name: name.to_owned(),
			value: evidence,
			limit: limit.to_owned(),
			pass,
		});
	}

	pub fn print(&self) {
		println!();
		println!("### Gates (docs/design/ecs.md 11.3)");
		println!();
		println!("| gate | measured | limit | verdict |");
		println!("|---|---|---|---|");
		for g in &self.0 {
			println!(
				"| {} | {} | {} | {} |",
				g.name,
				g.value,
				g.limit,
				if g.pass {
					"PASS"
				} else {
					"FAIL"
				}
			);
		}
		let failed = self.0.iter().filter(|g| !g.pass).count();
		println!();
		println!("{} gates, {} PASS, {} FAIL", self.0.len(), self.0.len() - failed, failed);
		if quick() {
			println!(
				"(quick mode: budgets of tens of milliseconds, so the verdicts are indicative only; the pool rows in particular move with the load)"
			);
		}
	}
}

/// Iterations of the spin loop per microsecond on this machine, measured once (the loop is a chain of dependent multiplications, so its
/// time does not depend on what else the core does).
pub fn spin_iterations_per_microsecond() -> f64 {
	const PROBE: u64 = 2_000_000;
	let mut best = f64::MAX;
	for _ in 0..7 {
		let started = Instant::now();
		spin(PROBE);
		best = best.min(started.elapsed().as_nanos() as f64);
	}
	PROBE as f64 / (best / 1_000.0)
}

/// Work per system, as the plan names it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Work {
	Empty,
	Micros(u32),
}

impl Work {
	/// Spin iterations that take about this long, given the calibration.
	pub fn iterations(
		self,
		per_microsecond: f64,
	) -> u64 {
		match self {
			Work::Empty => 0,
			Work::Micros(us) => (f64::from(us) * per_microsecond).round() as u64,
		}
	}

	pub fn label(self) -> String {
		match self {
			Work::Empty => "empty".to_owned(),
			Work::Micros(us) if us >= 1000 => format!("{} ms", us / 1000),
			Work::Micros(us) => format!("{us} us"),
		}
	}
}
