//! A request to save that a signal handler or another thread raises.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A flag that asks for a save when it is set. The flag is cleared when the request is taken.
#[derive(Debug, Clone)]
pub struct SaveFlag(pub Arc<AtomicBool>);

impl SaveFlag {
	/// Takes a pending request: true once per request.
	pub fn take(&self) -> bool {
		self.0.swap(false, Ordering::Relaxed)
	}
}
