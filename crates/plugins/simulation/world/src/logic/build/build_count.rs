//! How many worlds this process has built, for the test that checks a game holds one world (feature `build-counter`; a normal build has no counter).

use std::sync::atomic::{AtomicUsize, Ordering};

static BUILDS: AtomicUsize = AtomicUsize::new(0);

/// Notes that a world build started.
pub(super) fn note_build() {
	BUILDS.fetch_add(1, Ordering::SeqCst);
}

/// The number of world builds started in this process so far.
pub fn builds_made() -> usize {
	BUILDS.load(Ordering::SeqCst)
}
