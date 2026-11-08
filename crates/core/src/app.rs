//! Partial Rust port of the author's own engine (C++).
//!
//! The app: a `hecs::World`, the resources, the stages and the plugins. `finish` builds the plugins after their
//! dependencies, plans each stage and returns the runner. A stage ends in a boundary that applies the systems'
//! commands in the order of the reference run.

use std::any::TypeId;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use hecs::World;
use rayon::{ThreadPool, ThreadPoolBuilder};

use crate::graph::{LocalGraph, NodeDesc, PlanError, StagePlan, plan_federated};
use crate::plugin::{Condition, Entry, Plugin, PluginCtx, PluginKey, SetIds, Stage, repeated_name};
use crate::replace::resolve_replacements;
use crate::resources::{Handoff, Ids, Resources};
use crate::stage::{Node, StageRuntime};
use crate::time::{Frame, StepDriver, Stepping, Time};
use crate::vanilla::assign_vanilla_slots;

/// Catch-up ticks allowed in one frame until the app is told otherwise.
const DEFAULT_MAX_CATCH_UP: u32 = 5;

/// The app being built.
pub struct App {
	pub world: World,
	pub resources: Resources,
	/// The stages in run order: their numbers, and how they are shown in errors.
	stages: Vec<(usize, String)>,
	plugins: Vec<Box<dyn Plugin>>,
	/// How many plugins were added before `begin_mods`: the plugins from this number on are mods.
	first_mod: Option<usize>,
	stage_conditions: Vec<(usize, String, Condition)>,
}

impl App {
	/// An app with these stages, run in this order every tick.
	pub fn new<S: Stage>(stages: &[S]) -> Self {
		let mut resources = Resources::new();
		resources.insert(Time::default());
		Self {
			world: World::new(),
			resources,
			stages: stages.iter().map(|&stage| (stage.index(), format!("{stage:?}"))).collect(),
			plugins: Vec::new(),
			first_mod: None,
			stage_conditions: Vec::new(),
		}
	}

	/// The whole stage runs only in ticks where `condition` is true at its start.
	pub fn run_stage_if(
		&mut self,
		stage: impl Stage,
		condition: impl Fn(&Resources) -> bool + Send + Sync + 'static,
	) -> &mut Self {
		self.stage_conditions.push((stage.index(), format!("{stage:?}"), Box::new(condition)));
		self
	}

	/// Adds a plugin; it is built in `finish`, after the plugins it depends on.
	pub fn add_plugin(
		&mut self,
		plugin: impl Plugin + 'static,
	) -> &mut Self {
		self.plugins.push(Box::new(plugin));
		self
	}

	/// Every plugin added from here on is a mod and the ones added before are vanilla. The relative order of two vanilla systems then
	/// depends on the vanilla systems alone: a mod's systems fall around that order by their own edges and conflicts, and a mod whose
	/// edges would move one vanilla system against another makes `finish` return `PlanError::ModReordersVanilla`. A replacement stands
	/// in the place of the system it replaces. Calling it again changes nothing.
	pub fn begin_mods(&mut self) -> &mut Self {
		self.first_mod.get_or_insert(self.plugins.len());
		self
	}

	/// Builds the plugins, checks the handoffs, plans every stage and returns the runner.
	pub fn finish(self) -> Result<Runner, PlanError> {
		let Self {
			mut world,
			mut resources,
			stages: stage_list,
			plugins,
			first_mod,
			stage_conditions,
		} = self;
		let stage_indices: Vec<usize> = stage_list.iter().map(|(index, _)| *index).collect();
		check_stages(&stage_list)?;
		let order = build_order(&plugins)?;
		let mut ids = Ids::default();
		let mut sets = SetIds::default();
		let mut errors = Vec::new();
		// entries[stage][plugin in build order]
		let mut entries: Vec<Vec<Vec<Entry>>> = stage_indices.iter().map(|_| Vec::new()).collect();
		for &p in &order {
			let mut mine: Vec<Vec<Entry>> = stage_indices.iter().map(|_| Vec::new()).collect();
			let mut ctx = PluginCtx {
				world: &mut world,
				resources: &mut resources,
				plugin: plugins[p].key(),
				is_mod: first_mod.is_some_and(|first| p >= first),
				ids: &mut ids,
				sets: &mut sets,
				stages: &stage_indices,
				entries: &mut mine,
				errors: &mut errors,
			};
			plugins[p].build(&mut ctx);
			if let Some(name) = repeated_name(&mine) {
				errors.push(PlanError::DuplicateSystemName {
					plugin: plugins[p].key(),
					name: name.to_owned(),
				});
			}
			for (stage, list) in mine.into_iter().enumerate() {
				entries[stage].push(list);
			}
		}
		if let Some(error) = errors.into_iter().next() {
			return Err(error);
		}
		if let Some((system, resource)) = resources.first_inserted_too_late() {
			return Err(PlanError::OptionalResourceInsertedLater {
				system,
				resource,
			});
		}
		assign_vanilla_slots(&mut entries)?;
		resolve_replacements(&mut entries)?;
		let specs: Vec<Vec<Vec<NodeDesc>>> = entries
			.iter()
			.map(|stage| {
				stage.iter().map(|plugin| plugin.iter().map(Entry::desc).collect()).collect()
			})
			.collect();
		check_handoffs(&specs)?;
		let mut conditions = take_stage_conditions(stage_conditions, &stage_indices)?;
		let handoffs = handoff_links(&specs, &ids);
		let mut stages = Vec::new();
		for (s, (stage_specs, stage_entries)) in specs.into_iter().zip(entries).enumerate() {
			let locals: Vec<LocalGraph> =
				stage_specs.into_iter().map(LocalGraph::compile).collect();
			let plan = plan_federated(&locals)?;
			let mut names = Vec::new();
			let mut nodes = Vec::new();
			for entry in stage_entries.into_iter().flatten() {
				let inputs = entry.skip_inputs(&ids, &resources)?;
				names.push(entry.name);
				nodes.push(Node::new(entry.system, entry.condition, inputs));
			}
			stages.push(StageRuntime::new(
				stage_indices[s],
				plan,
				names,
				nodes,
				conditions[s].take(),
			));
		}
		let time = resources.handle::<Time>().expect("App::new inserts the time");
		let tick_rate = 1.0 / time.read().expect("time").delta();
		Ok(Runner {
			world,
			resources,
			stages,
			ticks: 0,
			executor: Executor::Serial,
			threads: default_threads(),
			pool: None,
			fuse: true,
			handoffs,
			time,
			driver: StepDriver::new(Stepping::Fixed {
				tick_rate,
				max_catch_up: DEFAULT_MAX_CATCH_UP,
			}),
		})
	}
}

/// The stage conditions by stage; a stage that is not in the app is a plan error.
fn take_stage_conditions(
	conditions: Vec<(usize, String, Condition)>,
	stages: &[usize],
) -> Result<Vec<Option<Condition>>, PlanError> {
	let mut by_stage: Vec<Option<Condition>> = stages.iter().map(|_| None).collect();
	for (stage, label, condition) in conditions {
		let Some(position) = stages.iter().position(|&s| s == stage) else {
			return Err(PlanError::UnknownConditionStage {
				stage: label,
			});
		};
		by_stage[position] = Some(condition);
	}
	Ok(by_stage)
}

/// No stage is listed twice.
fn check_stages(stages: &[(usize, String)]) -> Result<(), PlanError> {
	for (at, (index, label)) in stages.iter().enumerate() {
		if stages[..at].iter().any(|(earlier, _)| earlier == index) {
			return Err(PlanError::DuplicateStage {
				stage: label.clone(),
			});
		}
	}
	Ok(())
}

fn default_threads() -> usize {
	std::thread::available_parallelism().map_or(2, std::num::NonZero::get)
}

/// Where a handoff is made and taken, for the counters.
struct HandoffLink {
	/// The type of the handoff value; none for a handoff made by a hand-written system.
	type_id: Option<TypeId>,
	name: &'static str,
	producer: (usize, u32),
	consumers: Vec<(usize, u32)>,
}

/// The producer and consumers of every handoff, by stage and node number.
fn handoff_links(
	specs: &[Vec<Vec<NodeDesc>>],
	ids: &Ids,
) -> Vec<HandoffLink> {
	let mut links: BTreeMap<u32, HandoffLink> = BTreeMap::new();
	for (s, stage) in specs.iter().enumerate() {
		for (node, desc) in stage.iter().flatten().enumerate() {
			for &channel in &desc.produces {
				links.insert(
					channel,
					HandoffLink {
						type_id: ids.handoff_type(channel),
						name: ids.handoff_name(channel),
						producer: (s, node as u32),
						consumers: Vec::new(),
					},
				);
			}
		}
	}
	for (s, stage) in specs.iter().enumerate() {
		for (node, desc) in stage.iter().flatten().enumerate() {
			for channel in &desc.consumes {
				if let Some(link) = links.get_mut(channel) {
					link.consumers.push((s, node as u32));
				}
			}
		}
	}
	links.into_values().collect()
}

/// The plugins in build order: every plugin after its dependencies, otherwise in the order they were added.
fn build_order(plugins: &[Box<dyn Plugin>]) -> Result<Vec<usize>, PlanError> {
	let keys: Vec<PluginKey> = plugins.iter().map(|p| p.key()).collect();
	let dependencies: Vec<Vec<PluginKey>> = plugins.iter().map(|p| p.dependencies()).collect();
	for (i, key) in keys.iter().enumerate() {
		if keys[..i].contains(key) {
			return Err(PlanError::PluginAddedTwice {
				plugin: *key,
			});
		}
		if let Some(missing) = dependencies[i].iter().find(|dep| !keys.contains(dep)) {
			return Err(PlanError::MissingDependency {
				plugin: *key,
				dependency: *missing,
			});
		}
	}
	let mut built: Vec<usize> = Vec::with_capacity(plugins.len());
	while built.len() < plugins.len() {
		let ready = (0..plugins.len()).find(|i| {
			!built.contains(i)
				&& dependencies[*i].iter().all(|dep| built.iter().any(|&b| keys[b] == *dep))
		});
		let Some(next) = ready else {
			let plugins =
				(0..plugins.len()).filter(|i| !built.contains(i)).map(|i| keys[i]).collect();
			return Err(PlanError::DependencyCycle {
				plugins,
			});
		};
		built.push(next);
	}
	Ok(built)
}

/// Every handoff has one producer, and every consumer has it in its stage or an earlier one.
fn check_handoffs(specs: &[Vec<Vec<NodeDesc>>]) -> Result<(), PlanError> {
	let mut producer_stage: BTreeMap<u32, (usize, String)> = BTreeMap::new();
	for (s, stage) in specs.iter().enumerate() {
		for n in stage.iter().flatten() {
			for &ch in &n.produces {
				if let Some((_, other)) = producer_stage.insert(ch, (s, n.name.clone())) {
					return Err(PlanError::TwoProducers {
						first: other,
						second: n.name.clone(),
					});
				}
			}
		}
	}
	for (s, stage) in specs.iter().enumerate() {
		for n in stage.iter().flatten() {
			for ch in &n.consumes {
				match producer_stage.get(ch) {
					None => {
						return Err(PlanError::NoProducer {
							system: n.name.clone(),
						});
					}
					Some((ps, p)) if *ps > s => {
						return Err(PlanError::ProducedLater {
							system: n.name.clone(),
							stage: s,
							producer: p.clone(),
							producer_stage: *ps,
						});
					}
					_ => {}
				}
			}
		}
	}
	Ok(())
}

/// Which executor `Runner::tick` uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Executor {
	/// The serial fast path: every system in the order of the reference run on the calling thread.
	#[default]
	Serial,
	/// Every stage on the pool: the chains of each wave side by side.
	Pool,
	/// Each stage serial while light and on the pool once its measured serial time passes the break-even
	/// (re-measured every 64 ticks). Never changes a result.
	Auto,
}

/// How often one handoff was made and taken, and whether the takers ran fused with the maker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandoffStats {
	/// The type of the handoff value.
	pub name: &'static str,
	/// Times the producer ran.
	pub produced: u64,
	/// Runs of consumers that sit in the producer's chain: no wave boundary between them.
	pub taken_fused: u64,
	/// Runs of consumers in another chain or another stage.
	pub taken_split: u64,
}

/// Runs one stage the way the runner is set up: the executor, its pool (when it has one) and whether chains are fused.
fn run_stage(
	stage: &mut StageRuntime,
	world: &mut World,
	resources: &Resources,
	(executor, pool, fuse): (Executor, Option<&ThreadPool>, bool),
) {
	// pzr:opt D046 a stage with no systems is not entered; there is nothing to run and no boundary (scheduler tests, tick bench)
	if stage.is_empty() {
		return;
	}
	match (executor, pool) {
		(Executor::Pool, Some(pool)) => stage.run_pool(world, resources, pool, fuse),
		(Executor::Auto, Some(pool)) => stage.run_auto(world, resources, pool, fuse),
		_ => stage.run_serial(world, resources),
	}
}

/// The built app: runs ticks.
pub struct Runner {
	pub world: World,
	pub resources: Resources,
	stages: Vec<StageRuntime>,
	ticks: u64,
	executor: Executor,
	threads: usize,
	pool: Option<ThreadPool>,
	fuse: bool,
	handoffs: Vec<HandoffLink>,
	time: Arc<RwLock<Time>>,
	driver: StepDriver,
}

impl Runner {
	/// One tick on the chosen executor (the serial fast path unless `set_executor` says otherwise), then the end
	/// of the tick: handoff slots emptied and the clock advanced.
	pub fn tick(&mut self) {
		let how = (self.executor, self.pool.as_ref(), self.fuse);
		for stage in &mut self.stages {
			run_stage(stage, &mut self.world, &self.resources, how);
		}
		self.end_tick();
	}

	/// One tick like [`Runner::tick`] that also says how long each stage took, in the order of the stage list the app was made with.
	pub fn tick_timed(&mut self) -> Vec<Duration> {
		let how = (self.executor, self.pool.as_ref(), self.fuse);
		let mut times = Vec::with_capacity(self.stages.len());
		for stage in &mut self.stages {
			let started = Instant::now();
			run_stage(stage, &mut self.world, &self.resources, how);
			times.push(started.elapsed());
		}
		self.end_tick();
		times
	}

	/// One tick with each stage run wave by wave on one thread. Gives the state of `tick`.
	pub fn tick_by_waves(&mut self) {
		for stage in &mut self.stages {
			stage.run_by_waves(&mut self.world, &self.resources);
		}
		self.end_tick();
	}

	/// One tick with each stage's systems run on this thread in the order `order_of` gives for the stage's plan (every system
	/// after the ones it depends on): the chaos run, which finds state that depends on an order the plan does not fix.
	pub fn tick_in_orders(
		&mut self,
		mut order_of: impl FnMut(&StagePlan) -> Vec<u32>,
	) {
		for stage in &mut self.stages {
			stage.run_in_chosen_order(&mut self.world, &self.resources, &mut order_of);
		}
		self.end_tick();
	}

	/// Chooses the executor `tick` uses. `Pool` and `Auto` start the worker threads (`set_threads`).
	pub fn set_executor(
		&mut self,
		executor: Executor,
	) {
		self.executor = executor;
		self.pool = match executor {
			Executor::Serial => None,
			Executor::Pool | Executor::Auto => Some(self.build_pool()),
		};
	}

	/// The number of worker threads of the pool (default: the cores of the machine).
	pub fn set_threads(
		&mut self,
		threads: usize,
	) {
		self.threads = threads.max(1);
		if self.pool.is_some() {
			self.pool = Some(self.build_pool());
		}
	}

	/// Fuse chains into single tasks on the pool (default on). Off, every system is its own task: the test
	/// configuration, which must give the same state.
	pub fn set_fusion(
		&mut self,
		fuse: bool,
	) {
		self.fuse = fuse;
	}

	fn build_pool(&self) -> ThreadPool {
		ThreadPoolBuilder::new()
			.num_threads(self.threads)
			.thread_name(|i| format!("pz-sched-{i}"))
			.build()
			.expect("the worker threads start")
	}

	fn end_tick(&mut self) {
		self.resources.clear_slots();
		self.time.write().expect("time").advance();
		self.ticks += 1;
	}

	/// The counters of every handoff: how often it was made and taken, fused or split.
	pub fn handoff_stats(&self) -> Vec<HandoffStats> {
		self.handoffs.iter().map(|link| self.stats_of(link)).collect()
	}

	/// The counters of the handoff of type `T`; `None` when no system produces it.
	pub fn handoff_stats_of<T: Handoff>(&self) -> Option<HandoffStats> {
		let link = self.handoffs.iter().find(|link| link.type_id == Some(TypeId::of::<T>()))?;
		Some(self.stats_of(link))
	}

	fn stats_of(
		&self,
		link: &HandoffLink,
	) -> HandoffStats {
		let (stage, producer) = link.producer;
		let mut stats = HandoffStats {
			name: link.name,
			produced: self.stages[stage].runs_of(producer),
			taken_fused: 0,
			taken_split: 0,
		};
		let chains = &self.stages[stage].tasks(self.fuse).chains;
		for &(consumer_stage, consumer) in &link.consumers {
			let runs = self.stages[consumer_stage].runs_of(consumer);
			let fused = consumer_stage == stage
				&& chains.iter().any(|c| c.contains(&producer) && c.contains(&consumer));
			if fused {
				stats.taken_fused += runs;
			} else {
				stats.taken_split += runs;
			}
		}
		stats
	}

	/// Chooses how real time becomes ticks for `run_frame`, and sets the tick length accordingly.
	pub fn set_stepping(
		&mut self,
		stepping: Stepping,
	) {
		if let Stepping::Fixed {
			tick_rate,
			..
		} = stepping
		{
			self.time.write().expect("time").set_delta(1.0 / tick_rate);
		}
		self.driver = StepDriver::new(stepping);
	}

	/// One frame of the run loop: `real_time` is the wall time since the last frame (the only place the wall clock
	/// enters; no system reads it). Runs the ticks the stepping calls for and says how many ran.
	pub fn run_frame(
		&mut self,
		real_time: Duration,
	) -> Frame {
		let plan = self.driver.plan_frame(real_time.as_secs_f64());
		self.time.write().expect("time").set_delta(plan.delta);
		for _ in 0..plan.ticks {
			self.tick();
		}
		Frame {
			ticks_run: plan.ticks,
			alpha: plan.alpha,
			dropped_seconds: plan.dropped_seconds,
		}
	}

	/// Ticks run so far.
	pub fn ticks(&self) -> u64 {
		self.ticks
	}

	/// The plan of `stage`.
	pub fn plan(
		&self,
		stage: impl Stage,
	) -> Option<&StagePlan> {
		self.stage_runtime(stage).map(|s| &s.plan)
	}

	fn stage_runtime(
		&self,
		stage: impl Stage,
	) -> Option<&StageRuntime> {
		self.stages.iter().find(|s| s.index == stage.index())
	}

	/// The name of a system of `stage` by its node number in the plan.
	pub fn system_name(
		&self,
		stage: impl Stage,
		node: u32,
	) -> Option<&str> {
		self.stage_runtime(stage)?.system_name(node)
	}

	/// The systems of `stage` in the order of the reference run.
	pub fn order(
		&self,
		stage: impl Stage,
	) -> Vec<&str> {
		let Some(runtime) = self.stage_runtime(stage) else {
			return Vec::new();
		};
		runtime.plan.order.iter().filter_map(|&n| runtime.system_name(n)).collect()
	}
}
