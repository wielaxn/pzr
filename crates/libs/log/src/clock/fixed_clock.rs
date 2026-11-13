//! A clock that stands still, for tests.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use super::{Clock, LocalStamp};

/// Always reads the same local time; the uptime is set by hand.
#[derive(Debug)]
pub struct FixedClock {
	stamp: LocalStamp,
	uptime_ms: AtomicU64,
}

impl FixedClock {
	/// A clock showing `stamp` and an uptime of `uptime_ms`.
	pub fn new(stamp: LocalStamp, uptime_ms: u64) -> FixedClock {
		FixedClock {
			stamp,
			uptime_ms: AtomicU64::new(uptime_ms),
		}
	}

	/// Sets the uptime the next lines show.
	pub fn set_uptime_millis(&self, uptime_ms: u64) {
		self.uptime_ms.store(uptime_ms, Ordering::Relaxed);
	}
}

impl Clock for FixedClock {
	fn now(&self) -> LocalStamp {
		self.stamp
	}

	fn local_of(&self, _moment: SystemTime) -> LocalStamp {
		self.stamp
	}

	fn uptime_millis(&self) -> u64 {
		self.uptime_ms.load(Ordering::Relaxed)
	}
}
