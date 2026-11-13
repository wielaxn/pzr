//! The generation number of the filters: a call site's cached answer is good for one generation.

use std::sync::atomic::{AtomicU32, Ordering};

/// Starts at 1, so a call site that was never asked (cached generation 0) always asks.
static GENERATION: AtomicU32 = AtomicU32::new(1);

/// The generation now (one relaxed load).
pub fn current() -> u32 {
	GENERATION.load(Ordering::Relaxed)
}

/// Starts a new generation: every call site asks again on its next call. Called after any change of a filter, a level or the logger.
pub fn advance() {
	// 0 is never used: it is the "never asked" value of a fresh call site.
	let next = GENERATION.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
	if next == 0 {
		GENERATION.store(1, Ordering::Relaxed);
	}
}
