//! The frame and the tick the engine is at, which every line shows (`f:` in the compat set).
//!
//! These are two process-wide counters (the same reading for every thread, set by the loop that owns time), not logging state.

use std::sync::atomic::{AtomicU64, Ordering};

static FRAME: AtomicU64 = AtomicU64::new(0);
static TICK: AtomicU64 = AtomicU64::new(0);

/// Sets the frame number of the running world: 0 in the menu and while loading (spec LG11).
pub fn set_frame(frame: u64) {
	FRAME.store(frame, Ordering::Relaxed);
}

/// The frame number lines show.
pub fn frame() -> u64 {
	FRAME.load(Ordering::Relaxed)
}

/// Sets the simulation tick the native lines show.
pub fn set_tick(tick: u64) {
	TICK.store(tick, Ordering::Relaxed);
}

/// The tick native lines show.
pub fn tick() -> u64 {
	TICK.load(Ordering::Relaxed)
}
