//! One GPU test at a time, and a time limit for each.
//!
//! Several test threads that each make a GPU device, render and drop it at the same time crash the software Vulkan driver now and then (a
//! SIGSEGV, about one run in twenty with `--test-threads=3`), and a render under load can spin for ever. A test that opens a context calls
//! `take_the_gpu_for_this_test` first: the call waits until no other test of the binary holds the GPU, then holds it until the test's thread
//! ends (the test harness runs every test on a thread of its own). A watchdog starts when the GPU is taken; a test that holds it longer than
//! `TEST_TIME_LIMIT` stops the whole run with a message naming it, so a hang is a failure and not a stalled gate.
//!
//! Included by every GPU test binary as `#[path = "common/gpu_lock.rs"] mod gpu_lock;`.
#![allow(dead_code)] // the helpers of the shared scenes use it; a binary that opens no context only compiles it

use std::cell::RefCell;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

/// The longest a test may hold the GPU. The slowest GPU test takes about a minute on a loaded machine.
const TEST_TIME_LIMIT: Duration = Duration::from_secs(300);
/// How often the watchdog looks whether the test has ended.
const WATCHDOG_STEP: Duration = Duration::from_millis(50);
/// The exit code of a run stopped by the watchdog (the one of the `timeout` command).
const TIMED_OUT_EXIT_CODE: i32 = 124;

static GPU: Mutex<()> = Mutex::new(());

thread_local! {
	static HELD_BY_THIS_TEST: RefCell<Option<Hold>> = const { RefCell::new(None) };
}

/// The GPU, held until the test's thread ends; the watchdog is told when it is let go.
struct Hold {
	finished: Arc<AtomicBool>,
	_gpu: MutexGuard<'static, ()>,
}

impl Drop for Hold {
	fn drop(&mut self) {
		self.finished.store(true, Ordering::Release);
	}
}

/// Waits for the GPU and holds it for the rest of this test. A second call in the same test does nothing.
pub fn take_the_gpu_for_this_test() {
	HELD_BY_THIS_TEST.with(|held| {
		let mut held = held.borrow_mut();
		if held.is_none() {
			*held = Some(hold_the_gpu());
		}
	});
}

fn hold_the_gpu() -> Hold {
	let gpu = GPU.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
	let finished = Arc::new(AtomicBool::new(false));
	let test = thread::current().name().unwrap_or("a GPU test").to_owned();
	watch(test, Arc::clone(&finished));
	Hold {
		finished,
		_gpu: gpu,
	}
}

fn watch(
	test: String,
	finished: Arc<AtomicBool>,
) {
	thread::spawn(move || {
		let started = Instant::now();
		while started.elapsed() < TEST_TIME_LIMIT {
			if finished.load(Ordering::Acquire) {
				return;
			}
			thread::sleep(WATCHDOG_STEP);
		}
		// Written straight to the stderr: the test harness swallows what a test thread prints with `eprintln!`.
		let message = format!(
			"{test} held the GPU for more than {TEST_TIME_LIMIT:?}: stopping the run, a hung test is a failure\n"
		);
		let _ = std::io::stderr().write_all(message.as_bytes());
		std::process::exit(TIMED_OUT_EXIT_CODE);
	});
}
