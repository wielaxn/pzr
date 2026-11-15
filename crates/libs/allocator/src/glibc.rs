//! What can be asked of the C library's allocator: hand its free memory back to the system (feature `glibc-trim`, called through
//! `release_free_memory`) and keep fewer arenas and a lower trim threshold (feature `glibc-tuned`).

/// How many arenas the C library may make for the threads of the process.
#[cfg(feature = "glibc-tuned")]
const ARENA_MAX: libc::c_int = 2;
/// How much free memory the top of the heap may hold before it is given back to the system, in bytes.
#[cfg(feature = "glibc-tuned")]
const TRIM_THRESHOLD_BYTES: libc::c_int = 128 * 1024;

/// Gives the C library's free memory back to the system.
#[cfg(feature = "glibc-trim")]
#[allow(unsafe_code)]
pub(crate) fn trim() {
	// SAFETY: `malloc_trim` takes a number (the padding to keep at the top of the heap) and touches only the allocator's own free
	// memory; it may be called at any time from any thread.
	unsafe {
		libc::malloc_trim(0);
	}
}

// pzr:dev D415 with the feature `glibc-tuned` the C library keeps at most two arenas and gives free memory at the top of the heap back after 128 KiB; the stock has no counterpart
/// Sets the C library's allocator knobs; call it first thing in `main`, before the program starts threads. Does nothing in a build
/// without the feature `glibc-tuned`.
#[cfg(feature = "glibc-tuned")]
#[allow(unsafe_code)]
pub fn tune_at_start() {
	// SAFETY: `mallopt` takes two numbers and only changes the allocator's own settings; called before other threads exist, so no
	// allocator call races with it.
	unsafe {
		libc::mallopt(libc::M_ARENA_MAX, ARENA_MAX);
		libc::mallopt(libc::M_TRIM_THRESHOLD, TRIM_THRESHOLD_BYTES);
	}
}

#[cfg(not(feature = "glibc-tuned"))]
pub fn tune_at_start() {}
