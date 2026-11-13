//! The native set, the ring, the secrets list and the routing of one call to the two sets.
//! These tests make `debug` and `trace` calls, so they run in builds that keep those levels.

#![cfg(all(
	not(feature = "log-off"),
	any(debug_assertions, feature = "log-debug", feature = "log-trace")
))]

mod support;

use pz_log::{
	Level, Logger, NativeMode, Role, SourceDetail, categories, install, set_frame, set_tick,
};
use support::*;

struct Finder;

trait WorldView {
	fn view(&self);
}

impl Finder {
	fn search(&self) {
		pz_log::debug!(categories::NAV_PATH, "inherent call");
	}
}

impl WorldView for Finder {
	fn view(&self) {
		pz_log::debug!(categories::NAV_PATH, "trait call");
	}
}

fn native_config(dir: &std::path::Path, mode: NativeMode) -> pz_log::LogConfig {
	let mut config = config(Role::Client, dir.to_owned());
	config.native.mode = mode;
	config.native.level = Level::Trace;
	config
}

fn native_file(logger: &Logger) -> String {
	read(logger.native().path().expect("the native set is on"))
}

#[test]
fn the_native_set_is_off_by_default_and_writes_no_file() {
	let _turn = serial();
	let dir = scratch("native-off");
	let logger = install(Logger::start(config(Role::Client, dir.clone())).unwrap());
	pz_log::info!(categories::NAV_PATH, "goes nowhere");
	assert!(logger.native().path().is_none());
	assert!(!dir.join("pzr-logs").exists());
}

#[test]
fn a_native_text_line_carries_the_five_facts() {
	let _turn = serial();
	let dir = scratch("native-text");
	let logger = install(Logger::start(native_config(&dir, NativeMode::Text)).unwrap());
	set_tick(18234);
	set_frame(18240);
	Finder.search();
	Finder.view();
	pz_log::debug!(categories::NAV_PATH, "free function level");
	let text = native_file(&logger);
	let lines: Vec<&str> = text.lines().collect();
	assert_eq!(
		lines[0],
		"# pzr native log, format 1, started 12-11-2026 04:04:37"
	);
	assert!(
		lines[1].starts_with("# engine=pzr 0.1.0 rev=2f0adde game-build=42.22.0 e013dbb529"),
		"{}",
		lines[1]
	);
	assert!(
		lines[2].starts_with(
			"[t=18234 f=18240] DEBUG nav.path | native_set::Finder::search (libs/log/tests/native_set.rs:"
		),
		"{}",
		lines[2]
	);
	assert!(lines[2].ends_with(") inherent call"));
	assert!(
		lines[3].contains("native_set::<Finder as WorldView>::view ("),
		"{}",
		lines[3]
	);
	assert!(
		lines[4].contains("native_set::a_native_text_line_carries_the_five_facts ("),
		"{}",
		lines[4]
	);
	set_tick(0);
	set_frame(0);
}

#[test]
fn the_source_detail_short_and_none() {
	let _turn = serial();
	let dir = scratch("native-short");
	let mut config = native_config(&dir, NativeMode::Text);
	config.native.source_detail = SourceDetail::Short;
	let logger = install(Logger::start(config).unwrap());
	Finder.search();
	assert!(native_file(&logger).contains("DEBUG nav.path | Finder::search inherent call"));

	let dir = scratch("native-none");
	let mut config = native_config(&dir, NativeMode::Text);
	config.native.source_detail = SourceDetail::None;
	let logger = install(Logger::start(config).unwrap());
	Finder.search();
	assert!(native_file(&logger).contains("DEBUG nav.path | inherent call"));
}

#[test]
fn json_lines_have_a_field_for_each_fact() {
	let _turn = serial();
	let dir = scratch("native-json");
	let logger = install(Logger::start(native_config(&dir, NativeMode::Json)).unwrap());
	Finder.view();
	let text = native_file(&logger);
	let lines: Vec<&str> = text.lines().collect();
	assert!(lines[0].starts_with("{\"kind\":\"header\",\"format\":1,\"engine\":\"pzr\""));
	let event = lines[1];
	for field in [
		"\"kind\":\"event\"",
		"\"level\":\"debug\"",
		"\"category\":\"nav.path\"",
		"\"stock_category\":null",
		"\"module\":\"native_set\"",
		"\"function\":\"view\"",
		"\"type\":\"Finder\"",
		"\"trait\":\"WorldView\"",
		"\"message\":\"trait call\"",
	] {
		assert!(event.contains(field), "{field} missing in {event}");
	}
	assert!(event.contains("\"file\":\"libs/log/tests/native_set.rs\""));
	assert!(
		logger
			.native()
			.path()
			.unwrap()
			.to_string_lossy()
			.ends_with(".jsonl")
	);
}

#[test]
fn one_call_goes_to_the_compat_set_only_where_the_stock_logs_the_same_thing() {
	let _turn = serial();
	let dir = scratch("routing");
	let logger = install(Logger::start(native_config(&dir, NativeMode::Text)).unwrap());
	pz_log::info!(categories::LUA, "has a stock category");
	pz_log::info!(categories::NAV_PATH, "native only");
	let console = read(&dir.join("console.txt"));
	assert!(console.contains("has a stock category"));
	assert!(
		!console.contains("native only"),
		"a call with no stock category stays out of the compat files"
	);
	let native = native_file(&logger);
	assert!(native.contains("has a stock category") && native.contains("native only"));
}

#[test]
fn the_ring_keeps_the_last_lines_even_with_both_sets_off() {
	let _turn = serial();
	let dir = scratch("ring");
	let mut config = config(Role::Client, dir.clone());
	config.compat.enabled = false;
	config.ring.lines = 3;
	config.ring.level = Level::Debug;
	let logger = install(Logger::start(config).unwrap());
	for n in 0..5 {
		pz_log::debug!(categories::NAV_PATH, "step {n}");
	}
	pz_log::trace!(categories::NAV_PATH, "below the ring's level");
	let lines = logger.ring_lines();
	assert_eq!(lines.len(), 3);
	assert!(
		lines[0].ends_with("step 2") && lines[2].ends_with("step 4"),
		"{lines:?}"
	);
	assert!(!dir.join("console.txt").exists());
}

#[test]
fn a_registered_secret_never_reaches_any_output() {
	let _turn = serial();
	let dir = scratch("secret");
	let mut config = native_config(&dir, NativeMode::Json);
	config.ring.lines = 10;
	let logger = install(Logger::start(config).unwrap());
	logger.redactor().register("hunter2");
	pz_log::info!(
		categories::LUA,
		"login with password hunter2 for {}",
		"alice"
	);
	let everything = [
		read(&dir.join("console.txt")),
		native_file(&logger),
		logger.ring_lines().join("\n"),
		std::fs::read_dir(dir.join("Logs"))
			.unwrap()
			.map(|e| read(&e.unwrap().path()))
			.collect::<String>(),
	];
	for text in everything {
		assert!(!text.contains("hunter2"), "{text}");
		assert!(text.contains("password <redacted> for alice"), "{text}");
	}
}
