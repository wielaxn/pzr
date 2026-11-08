//! Partial Rust port of the author's own engine (C++).
//!
//! One stage ready to run, and the ways to run it: the serial fast path, the plan's waves on one thread, and the
//! pool that runs the chains of a wave side by side. Every way gives the same state, because systems that share
//! a wave touch nothing in common and the commands are applied at the boundary in the order of the reference run.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use hecs::World;
use rayon::ThreadPool;

use crate::graph::{StagePlan, Tasks};
use crate::plugin::Condition;
use crate::resources::{AnySlot, Resources};
use crate::system::ErasedSystem;
use std::sync::Arc;

/// The serial work of a stage below which the pool costs more than it saves: a cold wake-up of the pool was
/// measured at about 20 microseconds (the spike, ecs.md 19.4), so a stage must have twice that to be worth it.
const POOL_BREAK_EVEN: Duration = Duration::from_micros(40);

/// How many ticks pass between two measurements of a stage's serial time.
const REMEASURE_EVERY: u32 = 64;

/// The handoffs of a system registered with `skip_if_empty`.
struct SkipInputs(Vec<Arc<dyn AnySlot>>);

/// One system of a stage with what the runner keeps about it.
pub(crate) struct Node {
	system: Box<dyn ErasedSystem>,
	condition: Option<Condition>,
	/// The handoffs whose emptiness skips the system; none for a system that always runs (behind a box to keep the node small).
	skip: Option<Box<SkipInputs>>,
	enabled: bool,
	touched: bool,
	runs: u64,
}

impl Node {
	pub(crate) fn new(
		system: Box<dyn ErasedSystem>,
		condition: Option<Condition>,
		inputs: Vec<Arc<dyn AnySlot>>,
	) -> Mutex<Self> {
		Mutex::new(Self {
			system,
			condition,
			skip: (!inputs.is_empty()).then(|| Box::new(SkipInputs(inputs))),
			enabled: true,
			touched: false,
			runs: 0,
		})
	}

	// pzr:opt D045 a system that takes only empty handoffs is skipped, since its run on empty input changes nothing (skip_if_empty tests, net_pump)
	/// False when the system is switched off by its condition, or takes only empty handoffs and is skipped for it.
	/// Read when the system's turn comes, so its producers have run.
	fn should_run(&self) -> bool {
		self.enabled
			&& self.skip.as_ref().is_none_or(|inputs| inputs.0.iter().any(|slot| slot.is_filled()))
	}

	fn run_alone(
		&mut self,
		world: &mut World,
		resources: &Resources,
	) {
		let go = self.should_run();
		self.touched = go && self.system.run_exclusive(world, resources);
		self.runs += u64::from(go);
	}

	fn run_shared(
		&mut self,
		world: &World,
	) {
		let go = self.should_run();
		self.touched = go && self.system.run(world);
		self.runs += u64::from(go);
	}
}

fn lock(node: &Mutex<Node>) -> MutexGuard<'_, Node> {
	node.lock().unwrap_or_else(PoisonError::into_inner)
}

fn node_mut(node: &mut Mutex<Node>) -> &mut Node {
	node.get_mut().unwrap_or_else(PoisonError::into_inner)
}

/// Runs the nodes in this order on this thread; true when any left commands for the boundary.
fn run_in_order(
	nodes: &mut [Mutex<Node>],
	order: &[u32],
	world: &mut World,
	resources: &Resources,
) -> bool {
	let mut any = false;
	for &index in order {
		let node = node_mut(&mut nodes[index as usize]);
		node.run_alone(world, resources);
		any |= node.touched;
	}
	any
}

/// Runs one fused chain on this thread against the shared world.
fn run_chain(
	nodes: &[Mutex<Node>],
	chain: &[u32],
	world: &World,
) {
	for &index in chain {
		lock(&nodes[index as usize]).run_shared(world);
	}
}

/// When to use the pool for a stage: re-decided from the stage's own serial time every so often.
#[derive(Default)]
struct Probe {
	until_remeasure: u32,
	use_pool: bool,
}

pub(crate) struct StageRuntime {
	/// The number of the stage (`Stage::index`).
	pub(crate) index: usize,
	pub(crate) plan: StagePlan,
	/// The plan with every system its own chain: what the pool runs when fusion is off.
	unfused: Tasks,
	/// Indexed by the node numbers of the plan: plugin by plugin, in build order.
	nodes: Vec<Mutex<Node>>,
	names: Vec<String>,
	condition: Option<Condition>,
	has_conditions: bool,
	probe: Probe,
}

impl StageRuntime {
	pub(crate) fn new(
		index: usize,
		plan: StagePlan,
		names: Vec<String>,
		nodes: Vec<Mutex<Node>>,
		condition: Option<Condition>,
	) -> Self {
		let has_conditions = nodes.iter().any(|n| lock(n).condition.is_some());
		let unfused = Tasks::unfused(&plan.waves);
		Self {
			index,
			plan,
			unfused,
			nodes,
			names,
			condition,
			has_conditions,
			probe: Probe::default(),
		}
	}

	/// True when the stage has no systems: there is nothing to run and no boundary.
	pub(crate) fn is_empty(&self) -> bool {
		self.nodes.is_empty()
	}

	pub(crate) fn system_name(
		&self,
		node: u32,
	) -> Option<&str> {
		self.names.get(node as usize).map(String::as_str)
	}

	pub(crate) fn runs_of(
		&self,
		node: u32,
	) -> u64 {
		lock(&self.nodes[node as usize]).runs
	}

	pub(crate) fn tasks(
		&self,
		fuse: bool,
	) -> &Tasks {
		if fuse {
			&self.plan.tasks
		} else {
			&self.unfused
		}
	}

	/// Evaluates the conditions at the start of the stage; false when the whole stage is switched off.
	fn begin(
		&mut self,
		resources: &Resources,
	) -> bool {
		if self.condition.as_ref().is_some_and(|condition| !condition(resources)) {
			return false;
		}
		if self.has_conditions {
			for node in &mut self.nodes {
				let node = node_mut(node);
				if let Some(condition) = &node.condition {
					node.enabled = condition(resources);
				}
			}
		}
		true
	}

	/// The serial fast path: the systems in the order of the reference run, then the boundary.
	pub(crate) fn run_serial(
		&mut self,
		world: &mut World,
		resources: &Resources,
	) {
		if !self.begin(resources) {
			return;
		}
		if run_in_order(&mut self.nodes, &self.plan.order, world, resources) {
			self.boundary(world);
		}
	}

	/// The stage wave by wave on one thread: what the pool runs, without the threads.
	pub(crate) fn run_by_waves(
		&mut self,
		world: &mut World,
		resources: &Resources,
	) {
		if !self.begin(resources) {
			return;
		}
		let mut any = false;
		for wave in &self.plan.waves {
			any |= run_in_order(&mut self.nodes, wave, world, resources);
		}
		if any {
			self.boundary(world);
		}
	}

	/// The systems in the order `order_of` gives for this stage's plan (a chaos run), then the boundary.
	pub(crate) fn run_in_chosen_order(
		&mut self,
		world: &mut World,
		resources: &Resources,
		order_of: &mut dyn FnMut(&StagePlan) -> Vec<u32>,
	) {
		if !self.begin(resources) {
			return;
		}
		let order = order_of(&self.plan);
		if run_in_order(&mut self.nodes, &order, world, resources) {
			self.boundary(world);
		}
	}

	// pzr:opt D006 systems of a wave that share nothing run side by side on a pool; the result equals the serial order (sim-determinism)
	/// The chains of each wave side by side on the pool; a wave of one chain runs on this thread.
	pub(crate) fn run_pool(
		&mut self,
		world: &mut World,
		resources: &Resources,
		pool: &ThreadPool,
		fuse: bool,
	) {
		if !self.begin(resources) {
			return;
		}
		let tasks = if fuse {
			&self.plan.tasks
		} else {
			&self.unfused
		};
		for wave in &tasks.waves {
			if let [only] = wave[..] {
				run_in_order(&mut self.nodes, &tasks.chains[only as usize], world, resources);
				continue;
			}
			let (nodes, chains, shared): (&[Mutex<Node>], &[Vec<u32>], &World) =
				(&self.nodes, &tasks.chains, world);
			pool.in_place_scope(|scope| {
				for &chain in &wave[1..] {
					scope.spawn(move |_| run_chain(nodes, &chains[chain as usize], shared));
				}
				run_chain(nodes, &chains[wave[0] as usize], shared);
			});
		}
		if self.nodes.iter_mut().any(|node| node_mut(node).touched) {
			self.boundary(world);
		}
	}

	/// Serial while the stage is light, on the pool once its measured serial time passes the break-even.
	/// It chooses how to run and never what the result is.
	pub(crate) fn run_auto(
		&mut self,
		world: &mut World,
		resources: &Resources,
		pool: &ThreadPool,
		fuse: bool,
	) {
		if self.probe.until_remeasure == 0 {
			let started = Instant::now();
			self.run_serial(world, resources);
			let widest = self.tasks(fuse).widest_wave();
			self.probe.use_pool = started.elapsed() > POOL_BREAK_EVEN && widest > 1;
			self.probe.until_remeasure = REMEASURE_EVERY;
			return;
		}
		self.probe.until_remeasure -= 1;
		if self.probe.use_pool {
			self.run_pool(world, resources, pool, fuse);
		} else {
			self.run_serial(world, resources);
		}
	}

	/// Applies the commands the systems recorded, in the order of the reference run.
	fn boundary(
		&mut self,
		world: &mut World,
	) {
		for &index in &self.plan.order {
			let node = node_mut(&mut self.nodes[index as usize]);
			if std::mem::take(&mut node.touched) {
				node.system.apply_commands(world);
			}
		}
	}
}
