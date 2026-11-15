//! The program's memory allocator. With no feature it is the C library's; a feature picks one of the allocators compared in
//! `docs/performance/allocators.md`. The choice changes how memory is obtained and returned, never what the program computes.
//!
//! This crate names the allocator ([`Chosen`]); the program installs it with `#[global_allocator]` (a static in the client's library,
//! so its tests and examples run on it too). The counting allocator of the probes forwards to it, so a probe measures the chosen one.

mod choice;
mod glibc;
mod jemalloc;

pub use choice::{CHOSEN, Chosen};
pub use glibc::tune_at_start;

/// The allocator this build uses, for run reports and probe lines (`glibc`, `glibc-trim`, `jemalloc`, `mimalloc`, `rpmalloc`).
pub fn name() -> &'static str {
	choice::NAME
}

// pzr:dev D415 `release_free_memory` hands the allocator's free memory back to the system at the moments the program names (a world dropped, a world loaded); the stock has no counterpart
/// Gives the allocator's free memory back to the system. The program calls it when a world has been dropped and when a world has been
/// loaded, never on a timer and never per frame. Does nothing in a build whose allocator has no such call.
pub fn release_free_memory() {
	#[cfg(feature = "glibc-trim")]
	glibc::trim();
	#[cfg(all(feature = "jemalloc-purge", not(target_env = "msvc")))]
	jemalloc::purge();
}
