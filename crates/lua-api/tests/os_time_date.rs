//! `os.time`, `os.date` and `os.difftime` after the boot shim (spec/lua-vm/os-time-date.md, rules T1 to T13).
//!
//! The probe `o01_time` runs in the booted VM and every line it prints is compared with the golden lines of the
//! oracle's UTC run (`spec/lua-vm/expected/os-time-date.tsv`). `%c` follows the machine zone, so the same probe cases
//! also run in child processes with `TZ` set (the zone cannot change inside a running test process).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_api::boot_dedicated_server;

const ZONE_CHILD_VARIABLE: &str = "PZR_OS_TIME_ZONE_CHILD";
const UTC: &str = "UTC";
const NEW_YORK: &str = "America/New_York";
const ADELAIDE: &str = "Australia/Adelaide";

fn repo_path(relative: &str) -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.join(relative)
}

/// A VM booted over an install that holds nothing but an empty library file.
fn booted_vm() -> Lua {
	let root = std::env::temp_dir().join(format!(
		"pz-lua-api-os-time-{}-{:?}",
		std::process::id(),
		std::thread::current().id()
	));
	let _ = std::fs::remove_dir_all(&root);
	std::fs::create_dir_all(&root).unwrap();
	std::fs::write(root.join("stdlib.lua"), "").unwrap();
	let lua = Lua::new(LuaOptions::default()).unwrap();
	boot_dedicated_server(&lua, &root).unwrap();
	let _ = std::fs::remove_dir_all(&root);
	lua
}

fn eval_text(lua: &Lua, chunk: &str) -> String {
	let values = lua.eval(chunk, "=check").unwrap();
	values.first().and_then(Value::as_text).unwrap()
}

/// The lines the probe prints: the shared prelude and the probe, run with an emitter that collects the lines.
fn probe_lines(lua: &Lua) -> Vec<String> {
	let probes = repo_path("tests/oracle/lua_vm/probes");
	let prelude = std::fs::read_to_string(probes.join("prelude.lua")).unwrap();
	let probe = std::fs::read_to_string(probes.join("o01_time.lua")).unwrap();
	let lines = Rc::new(RefCell::new(Vec::<String>::new()));
	let sink = lines.clone();
	let emit = lua.create_function(move |_, args| {
		let line = args.first().and_then(Value::as_text).unwrap_or_default();
		sink.borrow_mut().push(line);
		Ok(Vec::new())
	});
	lua.load(&format!("{prelude}\n{probe}"), "=o01_time")
		.unwrap()
		.call(&[Value::Function(emit)])
		.unwrap();
	lines.take()
}

/// The probe prints object addresses and the current time; the golden lines have neither.
fn without_run_specific_text(text: &str) -> String {
	let mut cleaned = String::new();
	let mut rest = text;
	while let Some(at) = rest.find("table 0x") {
		cleaned.push_str(&rest[..at]);
		cleaned.push_str("table");
		let after_address =
			rest[at + "table 0x".len()..].trim_start_matches(|c: char| c.is_ascii_hexdigit());
		// The VM's text of an empty table also shows its braces.
		rest = after_address.strip_prefix("{  }").unwrap_or(after_address);
	}
	cleaned.push_str(rest);
	cleaned
}

fn is_clock_line(line: &str) -> bool {
	[
		"NOW",
		"getTimestamp",
		"System.currentTimeMillis",
		"DATE %Y-%m-%d @nil",
		"DATE *t @nil",
	]
	.iter()
	.any(|prefix| line.starts_with(prefix))
}

const GOLDEN_ERROR_MARKER: &str = "=> ERR ";
const GOLDEN_ERROR_SOURCE: &str = " in OsLib java.lang.RuntimeException";

/// Our errors are the message followed by the Java class name, as the pcall layer expects it; the golden line shows
/// `class message in OsLib java.lang.RuntimeException`. Both are turned into `message class` here.
fn golden_error_as_ours(line: &str) -> String {
	let Some(at) = line.find(GOLDEN_ERROR_MARKER) else {
		return line.to_string();
	};
	let start = at + GOLDEN_ERROR_MARKER.len();
	let detail = line[start..]
		.strip_suffix(GOLDEN_ERROR_SOURCE)
		.expect("every golden error line ends with the source marker");
	let (class, message) = detail.split_once(' ').unwrap();
	format!("{}{message} {class}", &line[..start])
}

fn golden_lines() -> Vec<String> {
	let text = std::fs::read_to_string(repo_path("spec/lua-vm/expected/os-time-date.tsv")).unwrap();
	text.trim_end_matches('\n')
		.split('\n')
		.filter(|line| !line.starts_with('#'))
		.map(golden_error_as_ours)
		.collect()
}

fn differences(expected: &[String], actual: &[String]) -> Vec<String> {
	let mut found = Vec::new();
	for (number, pair) in expected.iter().zip(actual).enumerate() {
		if pair.0 != pair.1 {
			found.push(format!(
				"line {}\n  expected: {}\n  actual:   {}",
				number + 1,
				pair.0,
				pair.1
			));
		}
	}
	if expected.len() != actual.len() {
		found.push(format!(
			"expected {} lines, got {}",
			expected.len(),
			actual.len()
		));
	}
	found
}

/// The oracle ran the probe with the machine zone set to UTC, so the golden lines are only right in that zone.
#[test]
fn the_probe_lines_equal_the_oracles_utc_run() {
	run_zone_child("probe_lines_child", UTC);
}

/// Only does something in a child process started by `run_zone_child`.
#[test]
fn probe_lines_child() {
	if std::env::var(ZONE_CHILD_VARIABLE).is_err() {
		return;
	}
	let lua = booted_vm();
	let printed = probe_lines(&lua)
		.into_iter()
		.filter(|line| !is_clock_line(line))
		.collect::<Vec<_>>()
		.join("\n");
	let actual: Vec<String> = without_run_specific_text(&printed)
		.split('\n')
		.map(str::to_string)
		.collect();
	let expected = golden_lines();
	let found = differences(&expected, &actual);
	assert!(
		found.is_empty(),
		"{} of {} lines differ:\n{}",
		found.len(),
		expected.len(),
		found.join("\n")
	);
}

#[test]
fn os_has_exactly_date_difftime_and_time() {
	let lua = booted_vm();
	let members = eval_text(
		&lua,
		"local names = {} for name in pairs(os) do names[#names + 1] = name end table.sort(names) return table.concat(names, ',')",
	);
	assert_eq!(members, "date,difftime,time");
}

#[test]
fn the_current_time_is_a_number_near_the_clock() {
	let lua = booted_vm();
	let before = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.unwrap()
		.as_secs_f64();
	let values = lua.eval("return os.time(), os.date('%Y')", "=now").unwrap();
	let now = values[0].as_number().unwrap();
	assert!(
		(now - before).abs() < 5.0,
		"os.time() {now} against clock {before}"
	);
	assert_eq!(values[1].as_text().unwrap().len(), 4);
}

#[test]
fn fields_are_cut_like_a_java_cast_and_the_table_is_left_alone() {
	let lua = booted_vm();
	let answers = eval_text(
		&lua,
		"local t = { year = 2021, month = 13, day = 32, hour = 25, min = 61, sec = 61 }
		 local r = os.time(t)
		 local out = { r, t.year, t.month, t.day, t.hour, t.min, t.sec, tostring(t.wday), tostring(t.yday) }
		 out[#out + 1] = os.time { year = 2020, month = 1, day = 1, hour = 0, sec = -1.9 }
		 out[#out + 1] = os.difftime(5, 3)
		 return table.concat(out, ' ')",
	);
	assert_eq!(
		answers,
		"1643767321 2021 13 32 25 61 61 nil nil 1577836799 2"
	);
}

#[test]
fn the_day_after_the_last_old_calendar_day_is_the_first_day_of_the_new_one() {
	// The day after 1582-10-04 is 1582-10-15; no instant is called 1582-10-05 to 1582-10-14 (T5).
	let lua = booted_vm();
	let answers = eval_text(
		&lua,
		"local last_old = os.time { year = 1582, month = 10, day = 4 }
		 local first_new = os.time { year = 1582, month = 10, day = 15 }
		 return (first_new - last_old) / 86400 .. ' ' .. os.date('%Y-%m-%d', last_old) .. ' ' .. os.date('%Y-%m-%d', first_new)
		   .. ' ' .. last_old .. ' ' .. first_new",
	);
	assert_eq!(answers, "1 1582-10-04 1582-10-15 -12219379200 -12219292800");
}

/// Runs this test binary again with `TZ` set, for the one test named.
fn run_zone_child(test_name: &str, zone: &str) {
	let output = Command::new(std::env::current_exe().unwrap())
		.args(["--exact", test_name, "--nocapture"])
		.env("TZ", zone)
		.env(ZONE_CHILD_VARIABLE, zone)
		.output()
		.unwrap();
	assert!(
		output.status.success(),
		"zone {zone}:\n{}\n{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
	// A filter that matches nothing also exits well; make sure the child test really ran.
	let report = String::from_utf8_lossy(&output.stdout);
	assert!(report.contains("1 passed"), "zone {zone}: {report}");
}

#[test]
fn percent_c_follows_the_new_york_zone_and_the_rest_stays_utc() {
	run_zone_child("machine_zone_child", NEW_YORK);
}

#[test]
fn percent_c_follows_the_adelaide_zone_and_the_rest_stays_utc() {
	run_zone_child("machine_zone_child", ADELAIDE);
}

/// What `%c` prints for 1700000000 and for 0 in the zone, from T10.
fn expected_machine_zone_texts(zone: &str) -> (&'static str, &'static str) {
	match zone {
		NEW_YORK => (
			"Tue Nov 14 17:13:20 EST 2023",
			"Wed Dec 31 19:00:00 EST 1969",
		),
		ADELAIDE => (
			"Wed Nov 15 08:43:20 ACDT 2023",
			"Thu Jan 01 09:30:00 ACST 1970",
		),
		other => panic!("no expected text for zone {other}"),
	}
}

/// Only does something in a child process started by `run_zone_child`.
#[test]
fn machine_zone_child() {
	let Ok(zone) = std::env::var(ZONE_CHILD_VARIABLE) else {
		return;
	};
	let lua = booted_vm();
	let (now_text, epoch_text) = expected_machine_zone_texts(&zone);
	assert_eq!(
		eval_text(&lua, "return os.date('%c', 1700000000)"),
		now_text
	);
	assert_eq!(eval_text(&lua, "return os.date('!%c', 0)"), epoch_text);
	// Everything else is in UTC whatever the zone is (T3, T10).
	assert_eq!(
		eval_text(&lua, "return os.date('%H %Z', 1700000000)"),
		"22 UTC"
	);
	assert_eq!(
		eval_text(
			&lua,
			"return os.time { year = 2021, month = 3, day = 14, hour = 2, min = 30 } .. ' ' \
			 .. os.time { year = 2021, month = 11, day = 7, hour = 1, min = 30, isdst = true }"
		),
		"1615689000 1636248600"
	);
}
