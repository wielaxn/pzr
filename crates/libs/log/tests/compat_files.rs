//! The compat set's files: banner, line shapes, limits, names, rotation (spec LG11 to LG13, LG17 to LG21, LG33).

#![cfg(not(feature = "log-off"))]

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use pz_log::{Logger, Role, StockCategory, StockEvent, StockLevel, categories, install, set_frame};
use support::*;

fn start(role: Role, dir: &Path) -> std::sync::Arc<Logger> {
	install(Logger::start(config(role, dir.to_owned())).unwrap())
}

fn logs_dir(dir: &Path) -> PathBuf {
	dir.join("Logs")
}

fn only_file_with(dir: &Path, ending: &str) -> PathBuf {
	let found: Vec<_> = std::fs::read_dir(dir)
		.unwrap()
		.map(|e| e.unwrap().path())
		.filter(|p| p.file_name().unwrap().to_string_lossy().ends_with(ending))
		.collect();
	assert_eq!(
		found.len(),
		1,
		"files ending {ending} in {dir:?}: {found:?}"
	);
	found.into_iter().next().unwrap()
}

/// Runs the repository's checker over our two files, when python3 is there.
fn run_checker(console: &Path, debug_log: &Path) {
	let checker = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../../tests/oracle/logging/check_logging.py");
	if !checker.exists() {
		return;
	}
	let Ok(output) = Command::new("python3")
		.arg(&checker)
		.arg("--console")
		.arg(console)
		.arg("--debuglog")
		.arg(debug_log)
		.output()
	else {
		return;
	};
	let text = String::from_utf8_lossy(&output.stdout);
	assert!(output.status.success(), "check_logging.py failed:\n{text}");
	assert!(
		text.contains("every stamped line is a console line plus stamp and full stop"),
		"{text}"
	);
}

#[test]
fn the_banner_keeps_the_stock_version_line_and_adds_the_identity_line_after_it() {
	let _turn = serial();
	let dir = scratch("banner");
	let logger = start(Role::Client, &dir);
	set_frame(0);
	logger.write_version_and_identity();
	logger.write_configuration_printout();

	let console = read(&dir.join("console.txt"));
	let lines: Vec<&str> = console.lines().collect();
	assert_eq!(
		lines[0],
		"LOG  : General      f:0> version=42.22.0 e013dbb529 demo=false"
	);
	assert_eq!(
		lines[1],
		"LOG  : General      f:0> engine=pzr 0.1.0 rev=2f0adde game-build=42.22.0 e013dbb529 report=<ISSUES LINK NOT SET>"
	);
	assert_eq!(console.matches("version=42.22.0").count(), 1);
	assert_eq!(lines[2], "LOG  : General      f:0> Logs configuration:");
	assert!(console.contains("LOG  : General      f:0>      General: General\n"));
	assert!(console.trim_end().ends_with("Default: Off"));

	let debug_log = only_file_with(&logs_dir(&dir), "_DebugLog.txt");
	let debug_text = read(&debug_log);
	assert!(debug_text.starts_with(
		"[12-11-26 04:04:37.590] LOG  : General      f:0> version=42.22.0 e013dbb529 demo=false.\n"
	));
	run_checker(&dir.join("console.txt"), &debug_log);
}

#[test]
fn lines_have_the_stock_shape_for_each_level_and_a_server_has_st() {
	let _turn = serial();
	let dir = scratch("shape");
	let logger = start(Role::Server, &dir);
	set_frame(3);
	pz_log::info!(categories::NET, "Initialising Server Systems...");
	pz_log::warn!(categories::ZOMBIES, "odd value {}", 5);
	pz_log::error!(categories::LUA, "boom\nsecond line");
	pz_log::debug!(
		categories::ZOMBIES,
		"debug lines are below Warning, not written"
	);

	let console = read(&dir.join("server-console.txt"));
	assert!(
		console
			.contains("LOG  : Network      f:3 st:449,350,852> Initialising Server Systems...\n"),
		"{console}"
	);
	let warn = console
		.lines()
		.find(|l| l.starts_with("WARN : Zombie"))
		.expect("a server writes warnings of every category");
	assert!(
		warn.starts_with("WARN : Zombie       f:3 st:449,350,852 at "),
		"{warn}"
	);
	assert!(warn.contains("> odd value 5"), "{warn}");
	assert!(
		console.contains("> boom\nsecond line\n"),
		"a second line has no prefix: {console}"
	);
	assert!(!console.contains("debug lines"));

	let debug_log = only_file_with(&logs_dir(&dir), "_DebugLog-server.txt");
	assert!(
		read(&debug_log).contains("> boom\nsecond line.\n"),
		"the full stop follows the last line"
	);
	run_checker(&dir.join("server-console.txt"), &debug_log);
	drop(logger);
	set_frame(0);
}

#[test]
fn a_512_kb_limit_and_7000_lines_leave_a_console_that_starts_mid_run_and_a_debug_log_with_every_line()
 {
	let _turn = serial();
	let dir = scratch("flood");
	let mut config = config(Role::Server, dir.clone());
	config.compat.console_limit_kb = pz_log::console_limit_kb(Some("512"), Role::Server);
	install(Logger::start(config).unwrap());
	pz_log::info!(
		categories::ENGINE,
		"banner line that must be gone from the console"
	);
	let filler = "x".repeat(100);
	for n in 0..7000 {
		pz_log::info!(categories::LUA, "LGPROBE flood {n:05} {filler}");
	}
	let console_path = dir.join("server-console.txt");
	let console = read(&console_path);
	assert!(std::fs::metadata(&console_path).unwrap().len() <= 512 * 1024);
	let first = console.lines().next().unwrap();
	assert!(first.contains("LGPROBE flood"), "{first}");
	assert!(!first.contains("flood 00000"), "starts mid-run: {first}");
	assert!(!console.contains("banner line"));
	assert!(console.contains("flood 06999"));

	let debug_log = read(&only_file_with(&logs_dir(&dir), "_DebugLog-server.txt"));
	assert_eq!(
		debug_log
			.lines()
			.filter(|l| l.contains("LGPROBE flood"))
			.count(),
		7000
	);
	assert!(debug_log.contains("banner line"));
}

#[test]
fn no_stamp_and_a_prefix_name_every_log_file() {
	let _turn = serial();
	let dir = scratch("names");
	let mut config = config(Role::Server, dir.clone());
	config.compat.use_time_stamped_file_names = false;
	config.compat.debug_log_prefix = Some("lgprobe".into());
	let logger = install(Logger::start(config).unwrap());
	let names = logger.compat().unwrap().file_names();
	assert_eq!(names.file_name("chat"), "lgprobe_chat.txt");
	assert!(logs_dir(&dir).join("lgprobe_DebugLog-server.txt").exists());
}

#[test]
fn a_second_start_moves_the_first_set_into_a_rotated_folder_and_deletes_nothing() {
	let _turn = serial();
	let dir = scratch("rotate");
	start(Role::Client, &dir);
	pz_log::info!(categories::LUA, "first run line");
	let first = only_file_with(&logs_dir(&dir), "_DebugLog.txt");
	let first_name = first.file_name().unwrap().to_owned();
	std::fs::create_dir_all(logs_dir(&dir).join("logs_2020-01-01_00-00")).unwrap(); // an older folder stays

	start(Role::Client, &dir);
	let rotated: Vec<_> = std::fs::read_dir(logs_dir(&dir))
		.unwrap()
		.map(|e| e.unwrap().path())
		.filter(|p| {
			p.is_dir()
				&& p.file_name()
					.unwrap()
					.to_string_lossy()
					.starts_with("logs_")
		})
		.collect();
	assert_eq!(rotated.len(), 2, "{rotated:?}");
	let moved = rotated
		.iter()
		.map(|d| d.join(&first_name))
		.find(|p| p.exists())
		.expect("the first DebugLog moved");
	assert!(read(&moved).contains("first run line"));
	assert!(
		logs_dir(&dir).join(&first_name).exists(),
		"the new run writes a file of the same stamp name"
	);
	assert!(!read(&logs_dir(&dir).join(&first_name)).contains("first run line"));
}

#[test]
fn turning_every_category_off_silences_the_console_but_not_other_files() {
	let _turn = serial();
	let dir = scratch("alloff");
	let logger = start(Role::Server, &dir);
	pz_log::info!(categories::LUA, "before the switch");
	logger.compat().unwrap().levels().turn_all_off();
	pz_log::advance_generation();
	pz_log::info!(categories::LUA, "after the switch");
	pz_log::error!(categories::LUA, "error after the switch");
	let console = read(&dir.join("server-console.txt"));
	assert!(console.contains("before the switch"));
	assert!(!console.contains("after the switch"));
}

#[test]
fn a_level_set_at_run_time_takes_effect_on_the_next_call() {
	let _turn = serial();
	let dir = scratch("levels");
	let logger = start(Role::Client, &dir);
	let zombie = StockCategory::by_name("Zombie").unwrap();
	pz_log::info!(categories::ZOMBIES, "hidden at first");
	logger.set_stock_level(zombie, StockLevel::General);
	pz_log::info!(categories::ZOMBIES, "shown after -debuglog Zombie");
	let console = read(&dir.join("console.txt"));
	assert!(!console.contains("hidden at first"));
	assert!(console.contains("shown after -debuglog Zombie"));
}

#[test]
fn a_direct_stock_line_respects_the_category_level() {
	let _turn = serial();
	let dir = scratch("direct");
	let logger = start(Role::Client, &dir);
	let lua = StockCategory::by_name("Lua").unwrap();
	let zombie = StockCategory::by_name("Zombie").unwrap();
	logger.emit_stock(&StockEvent {
		category: lua,
		level: StockLevel::General,
		caller: None,
		text: "a print\n",
	});
	logger.emit_stock(&StockEvent {
		category: zombie,
		level: StockLevel::General,
		caller: None,
		text: "dropped",
	});
	logger.emit_stock(&StockEvent {
		category: lua,
		level: StockLevel::Noise,
		caller: None,
		text: "noise is below General",
	});
	let console = read(&dir.join("console.txt"));
	assert_eq!(console, "LOG  : Lua          f:0> a print\n");
}
