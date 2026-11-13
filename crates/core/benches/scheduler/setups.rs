//! The ways a runner is run in the benchmarks: the executor and the number of worker threads.

use pz_entities::{Executor, Runner};

#[derive(Clone, Copy)]
pub struct Setup {
	pub label: &'static str,
	pub executor: Executor,
	pub threads: usize,
}

/// The serial fast path: no pool, no waves, the order of the reference run.
pub const SERIAL: Setup = Setup {
	label: "serial",
	executor: Executor::Serial,
	threads: 1,
};
/// Every stage on the pool, whatever its size: the cost of the barrier is visible.
pub const POOL_1: Setup = Setup {
	label: "pool 1 thread",
	executor: Executor::Pool,
	threads: 1,
};
pub const POOL_2: Setup = Setup {
	label: "pool 2 threads",
	executor: Executor::Pool,
	threads: 2,
};
pub const POOL_8: Setup = Setup {
	label: "pool 8 threads",
	executor: Executor::Pool,
	threads: 8,
};
/// A stage goes to the pool once its measured serial time passes the threshold.
pub const AUTO_8: Setup = Setup {
	label: "auto 8 threads",
	executor: Executor::Auto,
	threads: 8,
};

/// Sets the worker count first, so the pool is built once, with the right size.
pub fn apply(
	runner: &mut Runner,
	setup: Setup,
) {
	runner.set_threads(setup.threads);
	runner.set_executor(setup.executor);
}
