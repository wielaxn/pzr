//! The `log-profile` span writes its run time at trace when it ends.

#![cfg(feature = "log-profile")]

mod support;

use pz_log::{Level, Logger, NativeMode, Role, categories, install};
use support::*;

#[test]
fn a_span_writes_its_time_when_dropped() {
	let dir = scratch("span");
	let mut config = config(Role::Client, dir);
	config.native.mode = NativeMode::Text;
	config.native.level = Level::Trace;
	let logger = install(Logger::start(config).unwrap());
	{
		let _span = pz_log::span!(categories::SCHED_SYSTEM, "zombie_senses");
	}
	let text = read(logger.native().path().unwrap());
	assert!(text.contains("sched.system | "));
	assert!(text.contains("span zombie_senses took "));
}
