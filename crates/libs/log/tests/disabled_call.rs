//! A call that is off formats nothing and evaluates nothing (docs/plans/logging.md, "Zero cost when off").

#![cfg(not(feature = "log-off"))]

mod support;

use std::sync::atomic::{AtomicUsize, Ordering};

use pz_log::{Logger, categories, install};
use support::*;

static EVALUATIONS: AtomicUsize = AtomicUsize::new(0);

fn counted() -> u32 {
	EVALUATIONS.fetch_add(1, Ordering::Relaxed);
	7
}

#[test]
#[cfg(any(debug_assertions, feature = "log-debug", feature = "log-trace"))]
fn a_disabled_debug_call_evaluates_none_of_its_arguments() {
	let _turn = serial();
	let dir = scratch("disabled");
	let logger = Logger::start(config(pz_log::Role::Client, dir.clone())).unwrap();
	install(logger); // compat on, native off: a debug call of a native-only category is off
	for _ in 0..1000 {
		pz_log::debug!(categories::NAV_PATH, "value {}", counted());
	}
	assert_eq!(EVALUATIONS.load(Ordering::Relaxed), 0);
}

#[test]
fn an_enabled_call_evaluates_its_arguments_once_per_call() {
	let _turn = serial();
	let dir = scratch("enabled");
	let logger = Logger::start(config(pz_log::Role::Client, dir.clone())).unwrap();
	install(logger);
	let before = EVALUATIONS.load(Ordering::Relaxed);
	pz_log::info!(categories::LUA, "value {}", counted());
	pz_log::info!(categories::LUA, "value {}", counted());
	assert_eq!(EVALUATIONS.load(Ordering::Relaxed) - before, 2);
}

#[test]
fn with_no_logger_every_call_is_off() {
	let _turn = serial();
	pz_log::uninstall();
	let before = EVALUATIONS.load(Ordering::Relaxed);
	pz_log::error!(categories::LUA, "value {}", counted());
	assert_eq!(EVALUATIONS.load(Ordering::Relaxed), before);
}

#[test]
#[cfg(any(debug_assertions, feature = "log-debug", feature = "log-trace"))]
fn the_disabled_path_is_a_few_nanoseconds() {
	let _turn = serial();
	let dir = scratch("cost");
	install(Logger::start(config(pz_log::Role::Client, dir)).unwrap());
	let calls = 5_000_000u32;
	let start = std::time::Instant::now();
	for n in 0..calls {
		pz_log::debug!(categories::NAV_PATH, "step {}", std::hint::black_box(n));
	}
	let per_call = start.elapsed().as_nanos() as f64 / f64::from(calls);
	// an untaken branch is about 1 ns; the budget leaves room for a slow machine and an unoptimised test build
	assert!(per_call < 50.0, "{per_call} ns per disabled call");
}

/// In a release build with no `log-debug` or `log-trace`, a debug call is not in the program: it evaluates nothing even when both sets
/// would take it.
#[test]
#[cfg(not(any(debug_assertions, feature = "log-debug", feature = "log-trace")))]
fn a_compiled_out_call_evaluates_nothing_even_with_every_set_on() {
	let _turn = serial();
	let dir = scratch("compiled-out");
	let mut config = config(pz_log::Role::Client, dir);
	config.native.mode = pz_log::NativeMode::Text;
	config.native.level = pz_log::Level::Trace;
	config.ring.lines = 4;
	let logger = install(Logger::start(config).unwrap());
	pz_log::debug!(categories::LUA, "value {}", counted());
	pz_log::trace!(categories::LUA, "value {}", counted());
	assert_eq!(EVALUATIONS.load(Ordering::Relaxed), 0);
	assert!(logger.ring_lines().is_empty());
}
