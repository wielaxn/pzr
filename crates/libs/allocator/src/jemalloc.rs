//! What can be asked of jemalloc: a shorter decay of its free pages (feature `jemalloc-decay`) or none at all (feature `jemalloc-nodecay`) and a purge of them at a moment the program
//! names (feature `jemalloc-purge`, called through `release_free_memory`).

// pzr:dev D415 with the feature `jemalloc-decay` jemalloc returns its free pages to the system 3 seconds after they were freed (default 10 s for dirty pages, 10 s for the next stage) and does not keep a second stage; the stock has no counterpart
/// The configuration jemalloc reads when it starts (the symbol it looks for is the prefixed `_rjem_malloc_conf`): free pages that nothing touched
/// for 3 seconds go back to the system in one step. Long enough that steady play does not churn pages, short enough that a dropped
/// world's memory is gone soon.
#[cfg(all(feature = "jemalloc-decay", not(target_env = "msvc")))]
#[allow(unsafe_code)]
#[unsafe(export_name = "_rjem_malloc_conf")]
pub static MALLOC_CONF: Option<&'static core::ffi::c_char> = Some(
	// SAFETY: the byte string is static and ends in a zero byte, which is what jemalloc reads; `u8` and `c_char` have the same size.
	unsafe {
		&*(b"dirty_decay_ms:3000,muzzy_decay_ms:0\0"
			.as_ptr()
			.cast::<core::ffi::c_char>())
	},
);

// pzr:dev D415 with the feature `jemalloc-nodecay` jemalloc never returns free pages on a timer: no decay of dirty or muzzy pages, so the pages a frame frees are there for the next frame and only the purge calls hand them back; the stock has no counterpart
/// The configuration of `jemalloc-nodecay`: free pages stay with the process until a purge call (`release_free_memory`) returns them, so steady play
/// touches no page twice.
#[cfg(all(feature = "jemalloc-nodecay", not(target_env = "msvc")))]
#[allow(unsafe_code)]
#[unsafe(export_name = "_rjem_malloc_conf")]
pub static MALLOC_CONF_NO_DECAY: Option<&'static core::ffi::c_char> = Some(
	// SAFETY: the byte string is static and ends in a zero byte, which is what jemalloc reads; `u8` and `c_char` have the same size.
	unsafe {
		&*(b"dirty_decay_ms:-1,muzzy_decay_ms:-1\0"
			.as_ptr()
			.cast::<core::ffi::c_char>())
	},
);

/// The arena number that names every arena in jemalloc's `arena.<i>.purge` call.
#[cfg(all(feature = "jemalloc-purge", not(target_env = "msvc")))]
const ALL_ARENAS: u32 = 4096;

// pzr:dev D415 with the feature `jemalloc-purge` jemalloc's free pages go back to the system when a world is dropped and when a world has been loaded, and at no other time; the stock has no counterpart
/// Flushes this thread's cache and purges the free pages of every arena.
#[cfg(all(feature = "jemalloc-purge", not(target_env = "msvc")))]
#[allow(unsafe_code)]
pub(crate) fn purge() {
	let flush = c"thread.tcache.flush";
	let purge = std::ffi::CString::new(format!("arena.{ALL_ARENAS}.purge"))
		.expect("the name has no zero byte");
	// SAFETY: both names are control names of jemalloc that take no value (`mallctl` with no old or new value); the pointers are valid
	// zero-terminated strings for the length of the calls. A failed call (a non-zero answer) only means nothing was purged.
	unsafe {
		tikv_jemalloc_sys::mallctl(
			flush.as_ptr(),
			std::ptr::null_mut(),
			std::ptr::null_mut(),
			std::ptr::null_mut(),
			0,
		);
		tikv_jemalloc_sys::mallctl(
			purge.as_ptr(),
			std::ptr::null_mut(),
			std::ptr::null_mut(),
			std::ptr::null_mut(),
			0,
		);
	}
}
