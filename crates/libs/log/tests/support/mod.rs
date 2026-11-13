//! Helpers the integration tests share: scratch folders, a fixed clock and an identity.

#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::Arc;

use pz_log::clock::{Clock, FixedClock, LocalStamp};
use pz_log::{Identity, LogConfig, Role};

pub const STAMP: LocalStamp = LocalStamp {
	year: 2026,
	month: 11,
	day: 12,
	hour: 4,
	minute: 4,
	second: 37,
	millisecond: 590,
};

pub fn scratch(name: &str) -> PathBuf {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pz-log-{name}"));
	let _ = std::fs::remove_dir_all(&dir);
	std::fs::create_dir_all(&dir).unwrap();
	dir
}

pub fn identity() -> Identity {
	Identity {
		engine_version: "0.1.0".into(),
		git_revision: "2f0adde".into(),
		dirty: false,
		game_build: "42.22.0 e013dbb529".into(),
		stock_version_line: "version=42.22.0 e013dbb529 demo=false".into(),
	}
}

pub fn clock() -> Arc<dyn Clock> {
	Arc::new(FixedClock::new(STAMP, 449_350_852))
}

pub fn config(role: Role, cache: PathBuf) -> LogConfig {
	let mut config = LogConfig::new(role, cache, identity());
	config.clock = clock();
	config
}

pub fn read(path: &std::path::Path) -> String {
	std::fs::read_to_string(path).unwrap_or_default()
}

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The installed logger is process-wide, so the tests of one file that use it take turns.
pub fn serial() -> std::sync::MutexGuard<'static, ()> {
	SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}
