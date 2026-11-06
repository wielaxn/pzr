//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Plugins register systems into named stages; `finish` plans each stage (single planner or federated)
//! and returns a runner. A stage ends in a boundary that applies the systems' commands in order R.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::exec::Executor;
use super::graph::{
	LocalGraph, NodeDesc, PlanError, StagePlan, plan_federated_opts, plan_single_opts,
};
use super::system::{ErasedSystem, IntoSystem};
use super::world::World;

/// Which way the stage plans are built.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlanMode {
	Single,
	Federated,
}

/// A group of systems, resources and setup.
pub trait Plugin {
	fn name(&self) -> &'static str;
	fn dependencies(&self) -> Vec<&'static str> {
		Vec::new()
	}
	fn build(&self, ctx: &mut PluginCtx<'_>);
}

pub type Condition = Box<dyn Fn(&World) -> bool + Send + Sync>;

pub(crate) struct Entry {
	sys: Box<dyn ErasedSystem>,
	sets: Vec<u32>,
	before: Vec<u32>,
	after: Vec<u32>,
}

impl Entry {
	fn desc(&self) -> NodeDesc {
		let io = self.sys.io();
		NodeDesc {
			name: self.sys.name().to_owned(),
			access: self.sys.access().clone(),
			sets: self.sets.clone(),
			before: self.before.clone(),
			after: self.after.clone(),
			consumes: io.consumes.clone(),
			produces: io.produces.clone(),
		}
	}
}

#[derive(Default)]
struct Interner {
	ids: HashMap<&'static str, u32>,
}

impl Interner {
	fn id(&mut self, name: &'static str) -> u32 {
		let next = self.ids.len() as u32;
		*self.ids.entry(name).or_insert(next)
	}
}

/// The app being built.
pub struct App {
	pub world: World,
	stage_names: Vec<&'static str>,
	plugin_names: Vec<&'static str>,
	// [stage][plugin] -> entries in registration order
	entries: Vec<Vec<Vec<Entry>>>,
	conditions: Vec<Vec<Option<Condition>>>,
	sets: Interner,
	/// Fuse chains into tasks (default). Off only to price what fusion saves.
	pub fuse: bool,
}

/// What a plugin sees while it builds.
pub struct PluginCtx<'a> {
	pub world: &'a mut World,
	app_stage_names: &'a [&'static str],
	plugin: usize,
	entries: &'a mut Vec<Vec<Vec<Entry>>>,
	conditions: &'a mut Vec<Vec<Option<Condition>>>,
	sets: &'a mut Interner,
}

/// Adds ordering to the system just registered.
pub struct SystemBuilder<'a> {
	entry: &'a mut Entry,
	sets: &'a mut Interner,
}

impl SystemBuilder<'_> {
	pub fn in_set(self, set: &'static str) -> Self {
		let id = self.sets.id(set);
		self.entry.sets.push(id);
		self
	}
	pub fn before_set(self, set: &'static str) -> Self {
		let id = self.sets.id(set);
		self.entry.before.push(id);
		self
	}
	pub fn after_set(self, set: &'static str) -> Self {
		let id = self.sets.id(set);
		self.entry.after.push(id);
		self
	}
}

impl PluginCtx<'_> {
	fn stage_index(&self, stage: &str) -> usize {
		self.app_stage_names
			.iter()
			.position(|&s| s == stage)
			.unwrap_or_else(|| panic!("no stage named {stage}"))
	}

	/// Registers a function as a system of `stage`.
	pub fn add_system<M: 'static>(
		&mut self,
		stage: &str,
		name: &str,
		f: impl IntoSystem<M>,
	) -> SystemBuilder<'_> {
		let sys = f.into_system(name, self.world);
		self.add_boxed(stage, sys)
	}

	/// Registers a system that does not run when handoff `T` is empty this tick.
	pub fn add_system_skipping<M: 'static, T: super::world::Handoff>(
		&mut self,
		stage: &str,
		name: &str,
		f: impl IntoSystem<M>,
	) -> SystemBuilder<'_> {
		let sys = f.into_system_skipping::<T>(name, self.world);
		self.add_boxed(stage, sys)
	}

	/// Registers a ready-made system.
	pub fn add_boxed(&mut self, stage: &str, sys: Box<dyn ErasedSystem>) -> SystemBuilder<'_> {
		let s = self.stage_index(stage);
		let list = &mut self.entries[s][self.plugin];
		list.push(Entry {
			sys,
			sets: Vec::new(),
			before: Vec::new(),
			after: Vec::new(),
		});
		SystemBuilder {
			entry: list.last_mut().expect("just pushed"),
			sets: self.sets,
		}
	}

	/// All of this plugin's systems in `stage` run only while the condition holds (evaluated once at stage start).
	pub fn run_stage_if(
		&mut self,
		stage: &str,
		cond: impl Fn(&World) -> bool + Send + Sync + 'static,
	) {
		let s = self.stage_index(stage);
		self.conditions[s][self.plugin] = Some(Box::new(cond));
	}
}

impl App {
	pub fn new(stages: &[&'static str]) -> Self {
		Self {
			world: World::new(),
			stage_names: stages.to_vec(),
			plugin_names: Vec::new(),
			entries: stages.iter().map(|_| Vec::new()).collect(),
			conditions: stages.iter().map(|_| Vec::new()).collect(),
			sets: Interner::default(),
			fuse: true,
		}
	}

	/// Builds a plugin. Its dependencies must have been added already.
	pub fn add_plugin(&mut self, plugin: &dyn Plugin) -> Result<(), PlanError> {
		for d in plugin.dependencies() {
			if !self.plugin_names.contains(&d) {
				return Err(PlanError(format!(
					"plugin {} needs plugin {d}, which was not added",
					plugin.name()
				)));
			}
		}
		let idx = self.plugin_names.len();
		self.plugin_names.push(plugin.name());
		for s in 0..self.stage_names.len() {
			self.entries[s].push(Vec::new());
			self.conditions[s].push(None);
		}
		let mut ctx = PluginCtx {
			world: &mut self.world,
			app_stage_names: &self.stage_names,
			plugin: idx,
			entries: &mut self.entries,
			conditions: &mut self.conditions,
			sets: &mut self.sets,
		};
		plugin.build(&mut ctx);
		Ok(())
	}

	pub fn plugin_count(&self) -> usize {
		self.plugin_names.len()
	}

	pub fn system_count(&self) -> usize {
		self.entries.iter().flatten().map(Vec::len).sum()
	}

	/// The descriptions the planners work from: `[stage][plugin][system]`.
	pub fn specs(&self) -> Vec<Vec<Vec<NodeDesc>>> {
		self.entries
			.iter()
			.map(|st| {
				st.iter()
					.map(|p| p.iter().map(Entry::desc).collect())
					.collect()
			})
			.collect()
	}

	/// Checks the handoff rules across the whole app: every consumer has a producer in its stage or earlier,
	/// and every handoff has one producer.
	fn check_handoffs(&self, specs: &[Vec<Vec<NodeDesc>>]) -> Result<(), PlanError> {
		let mut producer_stage: BTreeMap<u32, (usize, String)> = BTreeMap::new();
		for (s, st) in specs.iter().enumerate() {
			for n in st.iter().flatten() {
				for &ch in &n.produces {
					if let Some((_, other)) = producer_stage.insert(ch, (s, n.name.clone())) {
						return Err(PlanError(format!(
							"two producers of one handoff: {other} and {}",
							n.name
						)));
					}
				}
			}
		}
		for (s, st) in specs.iter().enumerate() {
			for n in st.iter().flatten() {
				for ch in &n.consumes {
					match producer_stage.get(ch) {
						None => {
							return Err(PlanError(format!(
								"{} takes a handoff nobody produces",
								n.name
							)));
						}
						Some((ps, p)) if *ps > s => {
							return Err(PlanError(format!(
								"{} (stage {s}) takes a handoff produced later by {p} (stage {ps})",
								n.name
							)));
						}
						_ => {}
					}
				}
			}
		}
		Ok(())
	}

	/// Plans every stage and returns the runner.
	pub fn finish(self, mode: PlanMode, exec: Arc<dyn Executor>) -> Result<Runner, PlanError> {
		let specs = self.specs();
		self.check_handoffs(&specs)?;
		let kinds = self.world.kinds.clone();
		let plugin_count = self.plugin_names.len();
		let mut stages = Vec::new();
		for (s, ((st, mut entries), conds)) in specs
			.iter()
			.zip(self.entries)
			.zip(self.conditions)
			.enumerate()
		{
			let plan = match mode {
				PlanMode::Single => {
					let flat: Vec<&NodeDesc> = st.iter().flatten().collect();
					plan_single_opts(&flat, &kinds, self.fuse)?
				}
				PlanMode::Federated => {
					let locals: Vec<LocalGraph> = st
						.iter()
						.enumerate()
						.map(|(p, nodes)| LocalGraph::compile(p as u32, nodes.clone(), &kinds))
						.collect();
					plan_federated_opts(&locals, &kinds, self.fuse)?
				}
			};
			let node_ref = node_refs(&entries, mode);
			let systems = match mode {
				PlanMode::Single => vec![
					entries
						.drain(..)
						.flatten()
						.map(|e| Mutex::new(e.sys))
						.collect(),
				],
				PlanMode::Federated => entries
					.drain(..)
					.map(|p| p.into_iter().map(|e| Mutex::new(e.sys)).collect())
					.collect(),
			};
			let plugin_of: Vec<u32> = st
				.iter()
				.enumerate()
				.flat_map(|(p, v)| std::iter::repeat_n(p as u32, v.len()))
				.collect();
			stages.push(StageRuntime::new(
				self.stage_names[s],
				plan,
				systems,
				node_ref,
				plugin_of,
				conds,
				plugin_count,
			));
		}
		let Self { world, .. } = self;
		world.set_executor(exec.clone());
		Ok(Runner {
			world,
			stages,
			exec,
		})
	}
}

fn node_refs(entries: &[Vec<Entry>], mode: PlanMode) -> Vec<(u32, u32)> {
	match mode {
		PlanMode::Single => (0..entries.iter().map(Vec::len).sum::<usize>() as u32)
			.map(|g| (0, g))
			.collect(),
		PlanMode::Federated => entries
			.iter()
			.enumerate()
			.flat_map(|(p, v)| (0..v.len() as u32).map(move |l| (p as u32, l)))
			.collect(),
	}
}

/// Serial work below this runs on the calling thread even when a pool exists (ecs.md 6.4 item 5).
pub const PARALLEL_BREAK_EVEN_NS: f64 = 50_000.0;

/// One stage ready to run.
pub struct StageRuntime {
	pub name: &'static str,
	pub plan: StagePlan,
	systems: Vec<Vec<Mutex<Box<dyn ErasedSystem>>>>,
	node_ref: Vec<(u32, u32)>,
	plugin_of: Vec<u32>,
	conditions: Vec<Option<Condition>>,
	active: Vec<bool>,
	touched: Vec<AtomicBool>,
	any_touched: AtomicBool,
	serial_ema_ns: f64,
	runs: u64,
	/// Force the pool even for light stages (to price the pool itself).
	pub force_parallel: bool,
}

impl StageRuntime {
	fn new(
		name: &'static str,
		plan: StagePlan,
		systems: Vec<Vec<Mutex<Box<dyn ErasedSystem>>>>,
		node_ref: Vec<(u32, u32)>,
		plugin_of: Vec<u32>,
		conditions: Vec<Option<Condition>>,
		plugin_count: usize,
	) -> Self {
		let n = plan.n;
		Self {
			name,
			plan,
			systems,
			node_ref,
			plugin_of,
			conditions,
			active: vec![true; plugin_count],
			touched: (0..n).map(|_| AtomicBool::new(false)).collect(),
			any_touched: AtomicBool::new(false),
			serial_ema_ns: f64::MAX,
			runs: 0,
			force_parallel: false,
		}
	}

	fn eval_conditions(&mut self, world: &World) {
		for (p, c) in self.conditions.iter().enumerate() {
			if let Some(c) = c {
				self.active[p] = c(world);
			}
		}
	}

	#[inline]
	fn run_node(&self, g: u32, world: &World) {
		if !self.active[self.plugin_of[g as usize] as usize] {
			return;
		}
		let (p, l) = self.node_ref[g as usize];
		let mut sys = self.systems[p as usize][l as usize].lock().expect("system");
		if sys.run(world) {
			self.touched[g as usize].store(true, Ordering::Relaxed);
			self.any_touched.store(true, Ordering::Relaxed);
		}
	}

	fn run_serial(&self, world: &World) {
		for &g in &self.plan.order {
			self.run_node(g, world);
		}
	}

	fn run_waves(&self, world: &World, exec: &dyn Executor) {
		for wave in &self.plan.waves {
			exec.run_tasks(wave.len(), &|i| {
				for &g in &self.plan.tasks[wave[i] as usize] {
					self.run_node(g, world);
				}
			});
		}
	}

	/// Applies the commands the systems recorded, in order R.
	fn boundary(&mut self, world: &mut World) {
		if !*self.any_touched.get_mut() {
			return;
		}
		*self.any_touched.get_mut() = false;
		for &g in &self.plan.order {
			let t = self.touched[g as usize].get_mut();
			if std::mem::take(t) {
				let (p, l) = self.node_ref[g as usize];
				self.systems[p as usize][l as usize]
					.get_mut()
					.expect("system")
					.apply_commands(&mut world.store);
			}
		}
	}

	/// Runs the stage: conditions, the systems, the boundary.
	pub fn run(&mut self, world: &mut World, exec: &dyn Executor) {
		self.eval_conditions(world);
		self.runs += 1;
		let measure = self.runs % 64 == 1
			|| self.serial_ema_ns.is_infinite()
			|| self.serial_ema_ns == f64::MAX;
		// One wave of one task has nothing to run beside; anything else can use the pool.
		let parallel_ok = exec.threads() > 1
			&& (self.plan.waves.len() > 1 || self.plan.waves.first().is_some_and(|w| w.len() > 1));
		let heavy = self.serial_ema_ns >= PARALLEL_BREAK_EVEN_NS && self.serial_ema_ns != f64::MAX;
		if parallel_ok && (self.force_parallel || (heavy && !measure)) {
			self.run_waves(world, exec);
		} else if measure && !self.force_parallel {
			let t = Instant::now();
			self.run_serial(world);
			let ns = t.elapsed().as_nanos() as f64;
			self.serial_ema_ns = if self.serial_ema_ns == f64::MAX {
				ns
			} else {
				0.75 * self.serial_ema_ns + 0.25 * ns
			};
		} else {
			self.run_serial(world);
		}
		self.boundary(world);
	}
}

/// The built app: runs ticks.
pub struct Runner {
	pub world: World,
	pub stages: Vec<StageRuntime>,
	exec: Arc<dyn Executor>,
}

impl Runner {
	/// One tick: every stage in order, then the end of the tick (slots emptied, change readers cycled).
	pub fn tick(&mut self) {
		for st in &mut self.stages {
			st.run(&mut self.world, &*self.exec);
		}
		self.world.clear_slots();
		self.world.store.cycle_changes(0);
		self.world.tick += 1;
	}

	pub fn force_parallel(&mut self, on: bool) {
		for st in &mut self.stages {
			st.force_parallel = on;
		}
	}

	/// The barriers of a parallel tick: boundaries plus waves of the stages with more than one.
	pub fn sync_points(&self) -> usize {
		self.stages
			.iter()
			.map(|s| {
				1 + if s.plan.waves.len() > 1 {
					s.plan.waves.len()
				} else {
					0
				}
			})
			.sum()
	}

	/// Plan of the named stage printed: order, tasks and waves, edges counted.
	pub fn dump_stage(&self, i: usize) -> String {
		let st = &self.stages[i];
		let mut s = format!(
			"stage {} ({} systems, {} edges, {} tasks, {} waves)\n",
			st.name,
			st.plan.n,
			st.plan.edges.len(),
			st.plan.tasks.len(),
			st.plan.waves.len()
		);
		for (w, tasks) in st.plan.waves.iter().enumerate() {
			for &t in tasks {
				let names: Vec<String> = st.plan.tasks[t as usize]
					.iter()
					.map(|&g| {
						let (p, l) = st.node_ref[g as usize];
						st.systems[p as usize][l as usize]
							.lock()
							.expect("system")
							.name()
							.to_owned()
					})
					.collect();
				s.push_str(&format!("  wave {w}: {}\n", names.join(" -> ")));
			}
		}
		s
	}
}
