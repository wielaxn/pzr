//! Benchmark gate: what a disabled call costs. Run `cargo run --release -p pz-log --example disabled_cost`.
//!
//! Three loops: a call of an empty function (the baseline), a `debug!` call that no
//! output wants (the cached answer says off), and an `info!` call written to the compat file. The gate is that the disabled call stays
//! within a few nanoseconds of the baseline, with no formatting, no lock and no allocation.

use std::hint::black_box;
use std::time::Instant;

use pz_log::{Identity, LogConfig, Logger, Role, categories, install};

const CALLS: u64 = 200_000_000;
const WRITTEN_CALLS: u64 = 200_000;

/// A call site in a function the optimizer cannot look through, so each iteration really does the check.
#[inline(never)]
fn disabled_site(n: u64) {
	pz_log::debug!(categories::NAV_PATH, "step {}", n);
	black_box(n);
}

/// The same shape with nothing in it: the cost of the call itself.
#[inline(never)]
fn empty_site(n: u64) {
	black_box(n);
}

fn nanoseconds_per_call(calls: u64, start: Instant) -> f64 {
	start.elapsed().as_nanos() as f64 / calls as f64
}

fn main() {
	let dir = std::env::temp_dir().join(format!("pz-log-bench-{}", std::process::id()));
	let identity = Identity {
		engine_version: "bench".into(),
		git_revision: "none".into(),
		dirty: false,
		game_build: "bench".into(),
		stock_version_line: String::new(),
	};
	install(
		Logger::start(LogConfig::new(Role::Client, dir.clone(), identity)).expect("logger starts"),
	);

	let start = Instant::now();
	for n in 0..CALLS {
		empty_site(black_box(n));
	}
	let baseline = nanoseconds_per_call(CALLS, start);

	let start = Instant::now();
	for n in 0..CALLS {
		disabled_site(black_box(n));
	}
	let disabled = nanoseconds_per_call(CALLS, start);

	let start = Instant::now();
	for n in 0..WRITTEN_CALLS {
		pz_log::info!(categories::LUA, "written line {}", black_box(n));
	}
	let written = nanoseconds_per_call(WRITTEN_CALLS, start);

	println!("empty function call (baseline):   {baseline:7.2} ns per iteration");
	println!(
		"disabled debug! call:              {disabled:7.2} ns per call ({:+.2} ns against the baseline)",
		disabled - baseline
	);
	println!(
		"info! written to console + DebugLog: {written:7.0} ns per call (two unbuffered file writes)"
	);
	let _ = std::fs::remove_dir_all(&dir);
}
