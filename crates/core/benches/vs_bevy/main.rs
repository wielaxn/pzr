//! The scheduler of `pz-entities` against the scheduler of `bevy_ecs` on the same workloads (docs/performance/ecs-benchmarks.md).
//!
//! Run: `cargo bench -p pz-entities --manifest-path crates/Cargo.toml --bench vs_bevy` (about 100 s), or with `-- --quick` (a few
//! seconds). Bevy's multi-threaded executor takes its worker count from a process-wide pool that is made once, so the run starts one child
//! process per worker count (1, 2, 8) with `--threads N`; the parent runs the one-thread groups.

#[path = "../support/stats.rs"]
mod stats;
#[path = "../../tests/support/synthetic.rs"]
mod synthetic;

#[allow(dead_code)]
#[path = "../scheduler/fusion.rs"]
mod fusion;
#[allow(dead_code)]
#[path = "../scheduler/idle.rs"]
mod idle;
#[allow(dead_code)]
#[path = "../scheduler/planning.rs"]
mod planning;
#[allow(dead_code)]
#[path = "../scheduler/real_schedule.rs"]
mod real_schedule;
#[allow(dead_code)]
#[path = "../scheduler/commands.rs"]
mod scheduler_commands;
#[allow(dead_code)]
#[path = "../scheduler/setups.rs"]
mod setups;
#[allow(dead_code)]
#[path = "../scheduler/uniform.rs"]
mod uniform;

mod chains;
mod commands;
mod compare;
mod component_ids;
mod generated_schedule;
mod groups;
mod inactive;
mod param_kinds;
mod param_systems;
mod schedule_set;
mod uniform_schedule;

use std::process::Command;

use bevy_tasks::{ComputeTaskPool, TaskPoolBuilder};

use groups::Mode;

/// The worker counts of the multi-threaded comparison.
const THREADS: [usize; 3] = [1, 2, 8];
const THREADS_QUICK: [usize; 2] = [2, 8];

/// `--threads N`: this process is a child that runs the multi-threaded groups with N workers.
fn threads_argument() -> Option<usize> {
	let mut args = std::env::args();
	args.find(|a| a == "--threads")?;
	args.next()?.parse().ok()
}

fn main() {
	match threads_argument() {
		Some(threads) => multi_threaded(threads),
		None => single_threaded_and_children(),
	}
}

fn multi_threaded(threads: usize) {
	ComputeTaskPool::get_or_init(|| TaskPoolBuilder::new().num_threads(threads).build());
	println!();
	println!(
		"## {threads} worker threads (a child process: the bevy worker pool is made once per process)"
	);
	let mode = Mode::Multi(threads);
	groups::tick_overhead(mode);
	groups::parameter_systems(mode);
	groups::independent_work(mode);
	groups::real_with_work(mode);
	groups::chains(mode);
	groups::commands(mode);
}

fn single_threaded_and_children() {
	println!(
		"# pz-entities scheduler against bevy_ecs scheduler, {} threads on this machine",
		std::thread::available_parallelism().map_or(0, |n| n.get())
	);
	println!();
	println!("## One thread");
	let mode = Mode::Single;
	groups::tick_overhead(mode);
	groups::parameter_systems(mode);
	param_kinds::run();
	groups::independent_work(mode);
	groups::real_with_work(mode);
	groups::chains(mode);
	groups::commands(mode);
	groups::build_cost();
	groups::inactive_systems();
	let counts: &[usize] = if stats::quick() {
		&THREADS_QUICK
	} else {
		&THREADS
	};
	for &threads in counts {
		let mut child =
			Command::new(std::env::current_exe().expect("the benchmark knows its own path"));
		child.arg("--threads").arg(threads.to_string());
		if stats::quick() {
			child.arg("--quick");
		}
		let status = child.status().expect("the child process starts");
		assert!(status.success(), "the child with {threads} threads failed");
	}
}
