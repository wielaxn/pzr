//! Wall-clock and uptime readings behind a trait, so tests give fixed times.

mod fixed_clock;
mod local_stamp;
mod local_time;
mod system_clock;

pub use fixed_clock::FixedClock;
pub use local_stamp::LocalStamp;
pub use system_clock::SystemClock;

use std::time::SystemTime;

/// The time sources the sinks read.
pub trait Clock: Send + Sync + std::fmt::Debug {
	/// The local date and time now.
	fn now(&self) -> LocalStamp;
	/// The local date and time of a moment (the modification time of a file).
	fn local_of(&self, moment: SystemTime) -> LocalStamp;
	/// Milliseconds of a monotonic clock since the machine started (the `st:` field).
	fn uptime_millis(&self) -> u64;
}
