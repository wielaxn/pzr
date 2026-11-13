//! The machine's clock.

use std::sync::OnceLock;
use std::time::{Instant, SystemTime};

use super::local_time::local_stamp_of;
use super::{Clock, LocalStamp};

const UPTIME_FILE: &str = "/proc/uptime";

/// The real local time and the machine's uptime.
#[derive(Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
	fn now(&self) -> LocalStamp {
		local_stamp_of(SystemTime::now())
	}

	fn local_of(&self, moment: SystemTime) -> LocalStamp {
		local_stamp_of(moment)
	}

	fn uptime_millis(&self) -> u64 {
		machine_uptime_millis().unwrap_or_else(process_uptime_millis)
	}
}

/// The first number of `/proc/uptime` (seconds with a fraction), where the system has it.
fn machine_uptime_millis() -> Option<u64> {
	let text = std::fs::read_to_string(UPTIME_FILE).ok()?;
	let seconds: f64 = text.split_whitespace().next()?.parse().ok()?;
	Some((seconds * 1000.0) as u64)
}

/// Milliseconds since this function was first called: the stand-in where the machine's uptime is not readable.
fn process_uptime_millis() -> u64 {
	static START: OnceLock<Instant> = OnceLock::new();
	START.get_or_init(Instant::now).elapsed().as_millis() as u64
}
