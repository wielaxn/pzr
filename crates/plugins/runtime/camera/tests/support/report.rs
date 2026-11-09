//! The result lines of a replay: printed, and appended to the file `PZR_CAMERA_REPORT` names (one JSON line each) for the harness.

use std::io::Write;
use std::sync::Mutex;

static APPEND: Mutex<()> = Mutex::new(());

/// Records one check. A failed check also fails the test that asserts on the returned value.
pub fn check(
	name: &str,
	ok: bool,
	detail: &str,
) -> bool {
	println!(
		"{} {name}: {detail}",
		if ok {
			"PASS"
		} else {
			"FAIL"
		}
	);
	if let Ok(path) = std::env::var("PZR_CAMERA_REPORT") {
		let _guard = APPEND.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
		let line = serde_json::json!({"name": name, "ok": ok, "detail": detail});
		let mut file = std::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(&path)
			.expect("the report file can be opened");
		writeln!(file, "{line}").expect("the report line can be written");
	}
	ok
}

/// Records that a replay was skipped because the golden run is missing, so the harness can say BLOCKED.
pub fn skipped(why: &str) {
	if let Ok(path) = std::env::var("PZR_CAMERA_REPORT") {
		let _guard = APPEND.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
		let line = serde_json::json!({"skipped": why});
		let mut file = std::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(&path)
			.expect("the report file can be opened");
		writeln!(file, "{line}").expect("the report line can be written");
	}
}
