//! The worker threads that answer a batch of route requests side by side.
//!
//! A search is a pure query over the world (spec N1 to N15), so the requests of one tick can be answered in any order on any thread and give
//! the answers they would give one after another. Each worker takes a [`Searcher`] from a shared stock, answers a run of consecutive requests
//! with it and puts it back with what it has read, so the caches stay warm from one tick to the next. The answers are collected in the order
//! of the requests.

use std::num::NonZeroUsize;
use std::sync::{Mutex, OnceLock, PoisonError};

use pz_world::WorldView;
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};

use crate::logic::{PathAnswer, PathRequest, Searcher};

/// The most workers a batch uses unless the policy says otherwise: the measured gain stops growing before this on a busy machine.
const MOST_DEFAULT_WORKERS: usize = 8;
/// The fewest requests that are worth spreading over the workers: two searches of about 180 microseconds each are answered faster by two
/// workers than by one even when the threads have to be woken (measured, ecs.md 32); a lone request is not.
const DEFAULT_PARALLEL_FROM: usize = 2;
/// Runs of requests per worker: more than one, so that a worker that drew short searches takes another run.
const RUNS_PER_WORKER: usize = 4;

/// How a batch of requests is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchPolicy {
	/// The workers a batch may use; 1 answers on the calling thread.
	pub workers: usize,
	/// The fewest requests in a batch that are spread over the workers; a smaller batch is answered on the calling thread.
	pub parallel_from: usize,
}

impl Default for SearchPolicy {
	/// The cores of the machine up to [`MOST_DEFAULT_WORKERS`], for batches of [`DEFAULT_PARALLEL_FROM`] requests and more.
	fn default() -> SearchPolicy {
		let cores = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
		SearchPolicy {
			workers: cores.min(MOST_DEFAULT_WORKERS),
			parallel_from: DEFAULT_PARALLEL_FROM,
		}
	}
}

impl SearchPolicy {
	/// Every batch is answered on the calling thread.
	pub fn serial() -> SearchPolicy {
		SearchPolicy {
			workers: 1,
			parallel_from: DEFAULT_PARALLEL_FROM,
		}
	}
}

/// The worker threads and the searchers they share.
#[derive(Default)]
pub struct SearchWorkers {
	policy: SearchPolicy,
	/// Started when the first batch that is worth it comes (`None` inside: the threads could not be started).
	threads: OnceLock<Option<ThreadPool>>,
	stock: Mutex<Vec<Searcher>>,
}

impl SearchWorkers {
	/// The policy in use.
	pub fn policy(&self) -> SearchPolicy {
		self.policy
	}

	/// Chooses how batches are answered; the threads are started when a batch needs them.
	pub fn set_policy(
		&mut self,
		policy: SearchPolicy,
	) {
		self.policy = policy;
		self.threads = OnceLock::new();
	}

	/// Forgets the squares every searcher in the stock has read (a different world is going to be read).
	pub fn forget_world(&mut self) {
		let stock = self.stock.get_mut().unwrap_or_else(PoisonError::into_inner);
		stock.iter_mut().for_each(Searcher::forget_world);
	}

	/// Answers the requests side by side, in the order given, when the policy says a batch of this size is worth it; `None` when it is not
	/// (or no threads could be started), and the caller answers them itself.
	pub fn search(
		&self,
		world: &(dyn WorldView + Sync),
		requests: &[PathRequest],
	) -> Option<Vec<PathAnswer>> {
		// pzr:opt D001 a batch of two or more searches is spread over worker threads, a lone search stays on the caller (path_batches)
		if self.policy.workers < 2 || requests.len() < self.policy.parallel_from {
			return None;
		}
		let threads = self.threads.get_or_init(|| start_threads(self.policy.workers)).as_ref()?;
		let run_len = requests.len().div_ceil(self.policy.workers * RUNS_PER_WORKER).max(1);
		let runs: Vec<Vec<PathAnswer>> = threads.install(|| {
			requests.par_chunks(run_len).map(|run| self.search_run(world, run)).collect()
		});
		Some(runs.into_iter().flatten().collect())
	}

	fn search_run(
		&self,
		world: &dyn WorldView,
		run: &[PathRequest],
	) -> Vec<PathAnswer> {
		let mut searcher = self.take_searcher();
		let answers = run.iter().map(|request| searcher.search(world, request)).collect();
		self.put_back(searcher);
		answers
	}

	fn take_searcher(&self) -> Searcher {
		self.stock.lock().unwrap_or_else(PoisonError::into_inner).pop().unwrap_or_default()
	}

	fn put_back(
		&self,
		searcher: Searcher,
	) {
		self.stock.lock().unwrap_or_else(PoisonError::into_inner).push(searcher);
	}
}

fn start_threads(workers: usize) -> Option<ThreadPool> {
	ThreadPoolBuilder::new()
		.num_threads(workers)
		.thread_name(|index| format!("pz-nav-{index}"))
		.build()
		.ok()
}
