//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Executors: how a set of independent tasks is run. The serial executor is the reference; the pool
//! executor runs the same tasks on a dedicated rayon pool. Behind one trait so another pool can replace it.

use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};

/// Runs `n` independent tasks and returns when all are done.
pub trait Executor: Send + Sync {
	fn threads(&self) -> usize;
	fn run_tasks(&self, n: usize, f: &(dyn Fn(usize) + Sync));
}

/// Runs everything on the calling thread, in index order.
pub struct Serial;

impl Executor for Serial {
	fn threads(&self) -> usize {
		1
	}
	fn run_tasks(&self, n: usize, f: &(dyn Fn(usize) + Sync)) {
		for i in 0..n {
			f(i);
		}
	}
}

/// A dedicated rayon pool of a fixed size.
pub struct RayonExecutor {
	pool: ThreadPool,
	threads: usize,
}

impl RayonExecutor {
	pub fn new(threads: usize) -> Self {
		let pool = ThreadPoolBuilder::new()
			.num_threads(threads)
			.thread_name(|i| format!("sched-{i}"))
			.build()
			.expect("pool");
		Self { pool, threads }
	}
}

impl Executor for RayonExecutor {
	fn threads(&self) -> usize {
		self.threads
	}
	fn run_tasks(&self, n: usize, f: &(dyn Fn(usize) + Sync)) {
		match n {
			0 => {}
			1 => f(0),
			_ => self
				.pool
				.install(|| (0..n).into_par_iter().with_min_len(1).for_each(|i| f(i))),
		}
	}
}
