//! The scheduler benchmark suite of `pz-entities` (docs/design/ecs.md 11.3; results and reading: docs/performance/ecs-benchmarks.md).
//!
//! Run: `cargo bench -p pz-entities --manifest-path crates/Cargo.toml --bench scheduler` (about 95 s), or with `-- --quick` (a few seconds);
//! `-- --only idle|real_schedule|work_grid|break_even|cold|planning|plan_shape|commands|fusion` runs one group. The gates of the plan are evaluated and printed PASS or FAIL at the end. Every row is p50, the quartiles, p99 and p99.9 of
//! repeated ticks (or of batches of ticks when a tick is shorter than 10 us).

#[path = "../support/stats.rs"]
mod stats;
#[path = "../../tests/support/synthetic.rs"]
mod synthetic;

mod break_even;
mod cold;
mod commands;
mod fusion;
mod idle;
mod plan_shape;
mod planning;
mod real_schedule;
mod setups;
mod uniform;
mod work_grid;

fn main() {
	let mut gates = stats::Gates::default();
	println!(
		"# pz-entities scheduler benchmarks, {} threads on this machine",
		std::thread::available_parallelism().map_or(0, |n| n.get())
	);
	if stats::wanted("idle") {
		idle::run(&mut gates);
	}
	if stats::wanted("real_schedule") {
		real_schedule::run(&mut gates);
		real_schedule::run_with_work();
	}
	if stats::wanted("work_grid") {
		work_grid::run();
	}
	if stats::wanted("break_even") {
		break_even::run(&mut gates);
	}
	if stats::wanted("cold") {
		cold::run();
	}
	if stats::wanted("planning") {
		planning::run(&mut gates);
	}
	if stats::wanted("plan_shape") {
		plan_shape::run();
	}
	if stats::wanted("commands") {
		commands::run();
	}
	if stats::wanted("fusion") {
		fusion::run(&mut gates);
	}
	gates.print();
}
