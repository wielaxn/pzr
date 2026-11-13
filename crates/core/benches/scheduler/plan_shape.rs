//! The shape of the plans of the generated schedules, and what it bounds: how much of the work a wave plan and a plan with dependency counters
//! could overlap. No timing: counts of systems, waves and edges, and bounds in units of one system's work.
//!
//! Per stage, with `n` systems on `T` threads: serial is `n`; the wave bound runs the waves one after the other with a barrier between them
//! (a wave takes at least its longest fused chain and at least its work divided by `T`); the path bound starts a system the moment its
//! predecessors in the plan (explicit, handoff and conflict edges) are done, so it is the longest path, or `n / T` if that is more.
//! Both are lower bounds that ignore the cost of waking threads. Their ratio is what a barrier costs a plan of this shape.

use std::sync::Arc;

use pz_entities::{Runner, StageId};

use crate::stats::load_average;
use crate::synthetic::{Body, SynthConfig, SynthSchedule, build_runner, new_cells};

const THREADS: [usize; 3] = [2, 8, 32];

struct StageShape {
	systems: usize,
	waves: usize,
	widest_wave: usize,
	longest_path: usize,
	/// Work of each wave in units of one system, and the longest fused chain of the wave.
	wave_work: Vec<(usize, usize)>,
}

/// The longest path of the plan's edges, in systems; the order of the reference run is a topological order of them.
fn longest_path(
	systems: usize,
	order: &[u32],
	edges: &[(u32, u32)],
) -> usize {
	let mut depth = vec![1usize; systems];
	let mut successors: Vec<Vec<u32>> = vec![Vec::new(); systems];
	for &(from, to) in edges {
		successors[from as usize].push(to);
	}
	for &node in order {
		for &next in &successors[node as usize] {
			depth[next as usize] = depth[next as usize].max(depth[node as usize] + 1);
		}
	}
	depth.into_iter().max().unwrap_or(0)
}

fn stage_shape(
	runner: &Runner,
	stage: usize,
) -> Option<StageShape> {
	let plan = runner.plan(StageId(stage))?;
	let chain_length = |chain: u32| plan.tasks.chains[chain as usize].len();
	let wave_work = plan
		.tasks
		.waves
		.iter()
		.map(|wave| {
			(
				wave.iter().map(|&c| chain_length(c)).sum(),
				wave.iter().map(|&c| chain_length(c)).max().unwrap_or(0),
			)
		})
		.collect();
	Some(StageShape {
		systems: plan.n,
		waves: plan.waves.len(),
		widest_wave: plan.waves.iter().map(Vec::len).max().unwrap_or(0),
		longest_path: longest_path(plan.n, &plan.order, &plan.edges),
		wave_work,
	})
}

fn wave_bound(
	shape: &StageShape,
	threads: usize,
) -> usize {
	shape.wave_work.iter().map(|&(work, longest)| work.div_ceil(threads).max(longest)).sum()
}

fn path_bound(
	shape: &StageShape,
	threads: usize,
) -> usize {
	shape.longest_path.max(shape.systems.div_ceil(threads))
}

pub fn run() {
	println!();
	println!(
		"### Plan shape of the generated schedules (no timing; bounds in units of one system's work)"
	);
	println!("(load average at start: {})", load_average());
	println!();
	println!(
		"| schedule | systems | waves (all stages) | widest wave | longest paths (sum over stages) | threads | wave bound | path bound | wave bound / path bound |"
	);
	println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|");
	for (name, config) in [("real", SynthConfig::real(1)), ("stress", SynthConfig::stress(1))] {
		let schedule = Arc::new(SynthSchedule::generate(config));
		let cells = new_cells(schedule.cell_count());
		let runner = build_runner(&schedule, Body::Empty, &cells);
		let shapes: Vec<StageShape> =
			(0..config.stages).filter_map(|s| stage_shape(&runner, s)).collect();
		let systems: usize = shapes.iter().map(|s| s.systems).sum();
		let waves: usize = shapes.iter().map(|s| s.waves).sum();
		let widest = shapes.iter().map(|s| s.widest_wave).max().unwrap_or(0);
		let paths: usize = shapes.iter().map(|s| s.longest_path).sum();
		for threads in THREADS {
			let wave: usize = shapes.iter().map(|s| wave_bound(s, threads)).sum();
			let path: usize = shapes.iter().map(|s| path_bound(s, threads)).sum();
			println!(
				"| {name} | {systems} | {waves} | {widest} | {paths} | {threads} | {wave} | {path} | {:.2} |",
				wave as f64 / path as f64
			);
		}
	}
}
