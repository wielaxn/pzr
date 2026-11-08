//! The ways one scene is run: the executor, the threads, the fusion of chains, the order of unordered systems and the search workers.

use pz_entities::{Chaos, Disorder, Executor, Runner};
use pz_nav::{PathService, SearchPolicy};

/// The workers of the many-workers search policy.
pub const MANY_SEARCH_WORKERS: usize = 8;
/// The seed of the chaos orders.
pub const CHAOS_SEED: u64 = 7919;

/// How a tick is run.
#[derive(Debug, Clone, Copy)]
pub enum Way {
	/// The serial fast path.
	Serial,
	/// The plan wave by wave on one thread.
	ByWaves,
	/// The pool, with this many threads.
	Pool(usize),
	/// The pool for the stages that are heavy enough, with this many threads.
	Auto(usize),
	/// Every stage in a random order the plan allows.
	Chaos(Disorder),
}

/// One way to run the scene, with a name for the report.
#[derive(Debug, Clone, Copy)]
pub struct Variation {
	pub name: &'static str,
	pub way: Way,
	/// Chains run as one task on the pool.
	pub fusion: bool,
	/// Workers of the path searches (1 answers every batch on the calling thread).
	pub search_workers: usize,
}

impl Variation {
	/// The run every other run is compared with: serial systems, serial searches.
	pub const REFERENCE: Variation = Variation {
		name: "serial",
		way: Way::Serial,
		fusion: true,
		search_workers: 1,
	};

	/// Chooses the executor, threads, fusion and search policy on a fresh runner.
	pub fn apply(
		&self,
		runner: &mut Runner,
	) {
		runner.set_fusion(self.fusion);
		match self.way {
			Way::Serial | Way::ByWaves | Way::Chaos(_) => runner.set_executor(Executor::Serial),
			Way::Pool(threads) => {
				runner.set_threads(threads);
				runner.set_executor(Executor::Pool);
			}
			Way::Auto(threads) => {
				runner.set_threads(threads);
				runner.set_executor(Executor::Auto);
			}
		}
		let mut service = runner.resources.write::<PathService>().expect("the path service");
		service.set_search_policy(self.search_policy());
	}

	fn search_policy(&self) -> SearchPolicy {
		if self.search_workers <= 1 {
			return SearchPolicy::serial();
		}
		SearchPolicy {
			workers: self.search_workers,
			..SearchPolicy::default()
		}
	}

	/// Runs one tick the way this variation says.
	pub fn tick(
		&self,
		runner: &mut Runner,
		chaos: &mut Chaos,
	) {
		match self.way {
			Way::ByWaves => runner.tick_by_waves(),
			Way::Chaos(disorder) => runner.tick_in_orders(|plan| disorder.order(plan, chaos)),
			Way::Serial | Way::Pool(_) | Way::Auto(_) => runner.tick(),
		}
	}
}

/// Every run the determinism test compares with the reference.
pub fn all() -> Vec<Variation> {
	let mut runs = vec![
		Variation {
			name: "serial, 8 search workers",
			search_workers: MANY_SEARCH_WORKERS,
			..Variation::REFERENCE
		},
		Variation {
			name: "by waves",
			way: Way::ByWaves,
			..Variation::REFERENCE
		},
		Variation {
			name: "chaos, any valid order",
			way: Way::Chaos(Disorder::AnyValidOrder),
			..Variation::REFERENCE
		},
		Variation {
			name: "chaos, shuffled waves",
			way: Way::Chaos(Disorder::ShuffledWaves),
			..Variation::REFERENCE
		},
	];
	runs.extend(pool_runs());
	runs.extend(auto_runs());
	runs.extend(repeated_wide_pool_runs());
	runs
}

/// The runs the mod tests compare: the pools of 1, 2 and 8 threads fused and not, the plan wave by wave, and the two chaos orders.
pub fn for_mods() -> Vec<Variation> {
	let mut runs = pool_runs();
	runs.push(Variation {
		name: "by waves",
		way: Way::ByWaves,
		..Variation::REFERENCE
	});
	runs.push(Variation {
		name: "chaos, any valid order",
		way: Way::Chaos(Disorder::AnyValidOrder),
		..Variation::REFERENCE
	});
	runs.push(Variation {
		name: "chaos, shuffled waves",
		way: Way::Chaos(Disorder::ShuffledWaves),
		..Variation::REFERENCE
	});
	runs
}

/// The widest pool, fused and not, once more: a race shows as a difference in some runs and not in others.
fn repeated_wide_pool_runs() -> Vec<Variation> {
	let wide = |name, fusion| Variation {
		name,
		way: Way::Pool(MANY_SEARCH_WORKERS),
		fusion,
		search_workers: MANY_SEARCH_WORKERS,
	};
	vec![
		wide("pool 8, again", true),
		wide("pool 8 unfused, again", false),
		wide("pool 8, a third time", true),
		wide("pool 8 unfused, a third time", false),
	]
}

fn pool_runs() -> Vec<Variation> {
	const THREADS: [(usize, &str, &str); 3] = [
		(1, "pool 1", "pool 1 unfused"),
		(2, "pool 2", "pool 2 unfused"),
		(8, "pool 8", "pool 8 unfused"),
	];
	THREADS
		.iter()
		.flat_map(|&(threads, fused, unfused)| {
			[
				Variation {
					name: fused,
					way: Way::Pool(threads),
					search_workers: threads,
					..Variation::REFERENCE
				},
				Variation {
					name: unfused,
					way: Way::Pool(threads),
					fusion: false,
					search_workers: threads,
				},
			]
		})
		.collect()
}

fn auto_runs() -> Vec<Variation> {
	vec![
		Variation {
			name: "auto 8",
			way: Way::Auto(MANY_SEARCH_WORKERS),
			search_workers: MANY_SEARCH_WORKERS,
			..Variation::REFERENCE
		},
		Variation {
			name: "auto 8 unfused",
			way: Way::Auto(MANY_SEARCH_WORKERS),
			fusion: false,
			..Variation::REFERENCE
		},
	]
}
