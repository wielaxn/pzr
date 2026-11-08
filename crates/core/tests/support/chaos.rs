//! Partial Rust port of the author's own engine (C++).
//!
//! The chaos run (tests only): runs the systems of a generated schedule in a random order that the plan allows,
//! or wave by wave with each wave shuffled. If the state ever depends on the order among systems the plan leaves
//! unordered, a hash differs from the serial run's, so a missing declaration shows up.
//!
//! It works from the public plan (`Runner::plan`) and runs its own copies of the bodies of the generated
//! systems, which only touch the cells: the generated systems queue no commands and read no resources, so
//! nothing of the stage's start or boundary is skipped.

use std::collections::HashMap;
use std::sync::Arc;

use pz_entities::hecs::World;
use pz_entities::{Chaos, Disorder, Runner, StageId, StagePlan, random_valid_order};

use crate::synthetic::{
	Body, Cells, SynthConfig, SynthSchedule, build_runner, cells_hash, make_body, new_cells,
};

type SystemBody = Box<dyn FnMut(&World) + Send>;

/// One stage of the schedule: its plan and the body of each node.
struct ChaosStage {
	plan: StagePlan,
	bodies: Vec<SystemBody>,
}

/// The mixing bodies of a schedule, run in the orders the plan allows.
pub struct ChaosRun {
	stages: Vec<ChaosStage>,
	world: World,
}

impl ChaosRun {
	/// `runner` is built from `schedule`; the bodies work on `cells`, which `runner` does not use.
	pub fn new(
		schedule: &SynthSchedule,
		runner: &Runner,
		cells: &Cells,
	) -> Self {
		let stages = (0..schedule.config.stages)
			.map(|stage| {
				let plan = runner.plan(StageId(stage)).expect("stage").clone();
				let bodies = node_bodies(schedule, runner, stage, plan.n, cells);
				ChaosStage {
					plan,
					bodies,
				}
			})
			.collect();
		Self {
			stages,
			world: World::new(),
		}
	}

	/// One tick: every stage in its place, its systems in a chaotic order.
	pub fn tick(
		&mut self,
		chaos: &mut Chaos,
		disorder: Disorder,
	) {
		for stage in &mut self.stages {
			let order = disorder.order(&stage.plan, chaos);
			run_in_order(&mut stage.bodies, &order, &self.world);
		}
	}
}

/// The body of every node of a stage, found through the system's name in the plan (`scope::sys{id}`).
fn node_bodies(
	schedule: &SynthSchedule,
	runner: &Runner,
	stage: usize,
	nodes: usize,
	cells: &Cells,
) -> Vec<SystemBody> {
	let by_id: HashMap<u64, _> =
		schedule.systems[stage].iter().flatten().map(|s| (s.id, s)).collect();
	(0..nodes as u32)
		.map(|node| {
			let name = runner.system_name(StageId(stage), node).expect("node");
			let id = name.rsplit("::sys").next().and_then(|n| n.parse().ok()).expect("sys id");
			make_body(&schedule.config, by_id[&id], Body::Mix, cells)
		})
		.collect()
}

fn run_in_order(
	bodies: &mut [SystemBody],
	order: &[u32],
	world: &World,
) {
	for &node in order {
		bodies[node as usize](world);
	}
}

#[test]
fn any_valid_order_and_any_wave_shuffle_give_the_serial_state() {
	for disorder in [Disorder::AnyValidOrder, Disorder::ShuffledWaves] {
		for seed in 1..=3 {
			let schedule = Arc::new(SynthSchedule::generate(SynthConfig::real(seed)));
			let serial_cells = new_cells(schedule.cell_count());
			let chaos_cells = new_cells(schedule.cell_count());
			let mut serial = build_runner(&schedule, Body::Mix, &serial_cells);
			let planned = build_runner(&schedule, Body::Empty, &new_cells(schedule.cell_count()));
			let mut chaotic = ChaosRun::new(&schedule, &planned, &chaos_cells);
			let mut chaos = Chaos::new(seed * 7919);
			for _ in 0..30 {
				serial.tick();
				chaotic.tick(&mut chaos, disorder);
			}
			assert_eq!(cells_hash(&serial_cells), cells_hash(&chaos_cells), "seed {seed}");
		}
	}
}

#[test]
fn the_chaos_orders_differ_from_the_reference_order() {
	let schedule = Arc::new(SynthSchedule::generate(SynthConfig::real(1)));
	let runner = build_runner(&schedule, Body::Empty, &new_cells(schedule.cell_count()));
	let plan = runner.plan(StageId(0)).expect("stage");
	let mut chaos = Chaos::new(5);
	let orders: Vec<Vec<u32>> = (0..4).map(|_| random_valid_order(plan, &mut chaos)).collect();
	assert!(orders.iter().any(|o| *o != plan.order), "the chaos never left the reference order");
}
