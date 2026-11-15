//! A global allocator that counts allocations, for the benchmarks that report "allocations per edit". It only counts
//! while switched on, so timed passes pay one relaxed flag read per allocation.
//!
//! This is the only `unsafe` in the crate: a global allocator cannot be written without it. It is a thin wrapper that
//! forwards every call, unchanged, to the build's allocator (the C library's by default) and counts with atomics. It never reads or writes the
//! memory it hands out, so it adds no obligation beyond the ones the build's allocator already upholds. Benchmarks install it with
//! `#[global_allocator] static ALLOCATOR: CountingAllocator = CountingAllocator;`.

#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};

static COUNTING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static BYTES_ALLOCATED: AtomicU64 = AtomicU64::new(0);
static LIVE_BYTES: AtomicI64 = AtomicI64::new(0);

/// The allocator the counters forward to: the build's choice (`pz-allocator`), the C library's by default.
use pz_allocator::CHOSEN as INNER;

/// The counting allocator type; install it as the benchmark's `#[global_allocator]`.
pub struct CountingAllocator;

/// What the counters read at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Counts {
	/// Calls that obtained memory: `alloc`, `alloc_zeroed` and `realloc`.
	pub allocations: u64,
	/// Bytes requested by those calls (a `realloc` counts its new size).
	pub bytes_allocated: u64,
	/// Requested bytes allocated and not yet freed, counted since counting was switched on.
	pub live_bytes: i64,
}

impl Counts {
	/// The change between an earlier reading and this one.
	pub fn since(self, earlier: Counts) -> Counts {
		Counts {
			allocations: self.allocations - earlier.allocations,
			bytes_allocated: self.bytes_allocated - earlier.bytes_allocated,
			live_bytes: self.live_bytes - earlier.live_bytes,
		}
	}
}

/// Switches counting on or off. Counters keep their values when switched off.
pub fn set_counting(on: bool) {
	COUNTING.store(on, Ordering::Relaxed);
}

/// Reads the counters now; subtract an earlier reading with `Counts::since`.
pub fn counts() -> Counts {
	Counts {
		allocations: ALLOCATIONS.load(Ordering::Relaxed),
		bytes_allocated: BYTES_ALLOCATED.load(Ordering::Relaxed),
		live_bytes: LIVE_BYTES.load(Ordering::Relaxed),
	}
}

/// Sets every counter back to zero.
pub fn reset() {
	ALLOCATIONS.store(0, Ordering::Relaxed);
	BYTES_ALLOCATED.store(0, Ordering::Relaxed);
	LIVE_BYTES.store(0, Ordering::Relaxed);
}

fn count_obtained(bytes: usize) {
	ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
	BYTES_ALLOCATED.fetch_add(bytes as u64, Ordering::Relaxed);
	LIVE_BYTES.fetch_add(bytes as i64, Ordering::Relaxed);
}

// SAFETY: every method forwards its arguments unchanged to the build's allocator, which upholds the `GlobalAlloc` contract; the
// counters are plain atomics and never touch the memory.
unsafe impl GlobalAlloc for CountingAllocator {
	unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
		if COUNTING.load(Ordering::Relaxed) {
			count_obtained(layout.size());
		}
		// SAFETY: `layout` comes from the caller, who upholds the `GlobalAlloc::alloc` contract; the build's allocator is the
		// allocator that contract is written against.
		unsafe { INNER.alloc(layout) }
	}

	unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
		if COUNTING.load(Ordering::Relaxed) {
			count_obtained(layout.size());
		}
		// SAFETY: as in `alloc`: the caller's layout goes unchanged to the build's allocator.
		unsafe { INNER.alloc_zeroed(layout) }
	}

	unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
		if COUNTING.load(Ordering::Relaxed) {
			LIVE_BYTES.fetch_sub(layout.size() as i64, Ordering::Relaxed);
		}
		// SAFETY: the caller guarantees `pointer` came from this allocator with `layout`; every allocation here came
		// from the build's allocator with the same layout.
		unsafe { INNER.dealloc(pointer, layout) }
	}

	unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
		if COUNTING.load(Ordering::Relaxed) {
			ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
			BYTES_ALLOCATED.fetch_add(new_size as u64, Ordering::Relaxed);
			LIVE_BYTES.fetch_add(new_size as i64 - layout.size() as i64, Ordering::Relaxed);
		}
		// SAFETY: the caller guarantees `pointer`, `layout` and `new_size` meet the `GlobalAlloc::realloc` contract,
		// and `pointer` came from the build's allocator.
		unsafe { INNER.realloc(pointer, layout, new_size) }
	}
}
