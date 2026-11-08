//! Partial Rust port of the author's own engine (C++).
//!
//! The plan of one stage, federated (ecs.md 19): each plugin compiles a local graph of its own systems, and a
//! master joins the local graphs with the edges and conflicts that cross plugins. The reference order R is the
//! stable topological order of the explicit edges (ordering sets and handoffs), lowest node number first; every
//! conflicting pair is then ordered as R orders it, so any run that respects the plan gives the state of the
//! serial run. Waves are the levels of the edge graph: systems of one wave touch nothing in common.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use crate::access::Access;
use crate::plugin::PluginKey;
use crate::vanilla::reference_order;

/// What the planner knows about one system.
#[derive(Clone, Debug)]
pub struct NodeDesc {
	pub name: String,
	pub access: Access,
	pub sets: Vec<u32>,
	pub before: Vec<u32>,
	pub after: Vec<u32>,
	pub consumes: Vec<u32>,
	pub produces: Vec<u32>,
	/// Registered by a mod plugin (added after `App::begin_mods`). A mod system never changes the relative order of two vanilla ones.
	pub is_mod: bool,
	/// The place, among the systems of the stage, that the vanilla systems alone give this system or the vanilla system it replaces;
	/// none for a system that exists only because of a mod. Only set when the app has mods.
	pub vanilla_slot: Option<u32>,
}

/// Why an app could not be finished. Each case carries what it is about; `Display` gives the sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
	/// A system asks for a resource the app does not have.
	MissingResource {
		system: String,
		resource: &'static str,
	},
	/// A system takes an optional resource that was missing when it was registered but is in the app when it is finished: the
	/// system would silently never see it and declare no access to it.
	OptionalResourceInsertedLater {
		system: String,
		resource: &'static str,
	},
	/// A system was registered with `skip_if_empty` but takes no handoff, so there is nothing to be empty.
	SkipWithoutInput {
		system: String,
	},
	/// A system was registered in a stage that is not in the app.
	UnknownStage {
		stage: String,
	},
	/// A stage condition names a stage that is not in the app.
	UnknownConditionStage {
		stage: String,
	},
	/// One stage appears twice in the list the app was made with.
	DuplicateStage {
		stage: String,
	},
	/// A plugin type was added twice.
	PluginAddedTwice {
		plugin: PluginKey,
	},
	/// A plugin depends on a plugin that was not added.
	MissingDependency {
		plugin: PluginKey,
		dependency: PluginKey,
	},
	/// Plugins that depend on each other in a ring.
	DependencyCycle {
		plugins: Vec<PluginKey>,
	},
	/// A plugin gave two of its systems one shown name.
	DuplicateSystemName {
		plugin: PluginKey,
		name: String,
	},
	/// Two systems produce the same handoff.
	TwoProducers {
		first: String,
		second: String,
	},
	/// A system takes a handoff nobody produces.
	NoProducer {
		system: String,
	},
	/// A system takes a handoff that is only produced in a later stage.
	ProducedLater {
		system: String,
		stage: usize,
		producer: String,
		producer_stage: usize,
	},
	/// Systems whose ordering asks form a ring.
	OrderingCycle {
		systems: Vec<String>,
	},
	/// Two systems replace the same function.
	TwoReplacements {
		replaced: &'static str,
		first: String,
		second: String,
	},
	/// A system replaces a function no system was registered from.
	ReplacesNothing {
		system: String,
		replaced: &'static str,
	},
	/// Systems that replace each other in a ring.
	ReplacementCycle {
		systems: Vec<String>,
	},
	/// A replacement was registered in another stage than the system it replaces.
	ReplacementInOtherStage {
		system: String,
		replaced: String,
	},
	/// The ordering a mod system asks for would put two vanilla systems in another order than they have without mods.
	ModReordersVanilla {
		system: String,
		first: String,
		second: String,
	},
}

impl std::fmt::Display for PlanError {
	fn fmt(
		&self,
		f: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		match self {
			Self::MissingResource {
				system,
				resource,
			} => write!(f, "system {system} needs resource {resource}, which is missing"),
			Self::OptionalResourceInsertedLater {
				system,
				resource,
			} => write!(
				f,
				"system {system} was registered before optional resource {resource} was inserted, so it never sees it; insert the \
				 resource before the plugins that read it"
			),
			Self::SkipWithoutInput {
				system,
			} => write!(
				f,
				"system {system} is registered with skip_if_empty but takes no handoff; there is nothing that could be empty"
			),
			Self::UnknownStage {
				stage,
			} => write!(f, "no stage named {stage}"),
			Self::UnknownConditionStage {
				stage,
			} => write!(f, "a condition names stage {stage}, which is not in the app"),
			Self::DuplicateStage {
				stage,
			} => write!(f, "stage {stage} is listed twice"),
			Self::PluginAddedTwice {
				plugin,
			} => write!(f, "plugin {plugin} was added twice"),
			Self::MissingDependency {
				plugin,
				dependency,
			} => write!(f, "plugin {plugin} needs plugin {dependency}, which was not added"),
			Self::DependencyCycle {
				plugins,
			} => write!(f, "plugin dependency cycle among: {}", join(plugins)),
			Self::DuplicateSystemName {
				plugin,
				name,
			} => write!(
				f,
				"plugin {plugin} has two systems named {name}; give one a name with `named`"
			),
			Self::TwoProducers {
				first,
				second,
			} => write!(f, "two producers of one handoff: {first} and {second}"),
			Self::NoProducer {
				system,
			} => write!(f, "{system} takes a handoff nobody produces"),
			Self::ProducedLater {
				system,
				stage,
				producer,
				producer_stage,
			} => write!(
				f,
				"{system} (stage {stage}) takes a handoff produced later by {producer} (stage {producer_stage})"
			),
			Self::OrderingCycle {
				systems,
			} => write!(f, "ordering cycle among: {}", join(systems)),
			Self::TwoReplacements {
				replaced,
				first,
				second,
			} => write!(f, "{first} and {second} both replace {replaced}"),
			Self::ReplacesNothing {
				system,
				replaced,
			} => write!(f, "{system} replaces {replaced}, which no system was registered from"),
			Self::ReplacementCycle {
				systems,
			} => write!(f, "replacement cycle among: {}", join(systems)),
			Self::ReplacementInOtherStage {
				system,
				replaced,
			} => write!(f, "{system} replaces {replaced} from another stage"),
			Self::ModReordersVanilla {
				system,
				first,
				second,
			} => write!(
				f,
				"mod system {system} would put the vanilla systems {first} and {second} in another order than they have without mods"
			),
		}
	}
}

fn join(items: &[impl std::fmt::Display]) -> String {
	let shown: Vec<String> = items.iter().map(ToString::to_string).collect();
	shown.join(", ")
}

impl std::error::Error for PlanError {}

/// The plan of one stage. Node numbers are global: plugin by plugin, in build order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagePlan {
	pub n: usize,
	/// The reference order R.
	pub order: Vec<u32>,
	/// Explicit, data and conflict edges (conflicts oriented by R), sorted and unique.
	pub edges: Vec<(u32, u32)>,
	/// Node numbers by wave; a barrier separates waves.
	pub waves: Vec<Vec<u32>>,
	/// The same plan with chains fused into tasks: what the parallel executor runs.
	pub tasks: Tasks,
}

/// Chains of systems run back to back on one thread, and the waves of those chains.
///
/// A chain is a run of systems where each has no other successor than the next and the next no other
/// predecessor (after the transitive reduction of the edges), so no other system can run between them and
/// fusing them costs no parallelism. Exclusive systems are never fused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tasks {
	/// Node numbers of each chain, in the order of the reference run.
	pub chains: Vec<Vec<u32>>,
	/// Chain numbers by wave.
	pub waves: Vec<Vec<u32>>,
}

impl Tasks {
	/// Every system its own chain, in the waves of the node plan: the plan with fusion switched off.
	pub fn unfused(waves: &[Vec<u32>]) -> Self {
		let mut chains = Vec::new();
		let mut task_waves = Vec::with_capacity(waves.len());
		for wave in waves {
			let first = chains.len() as u32;
			chains.extend(wave.iter().map(|&node| vec![node]));
			task_waves.push((first..chains.len() as u32).collect());
		}
		Self {
			chains,
			waves: task_waves,
		}
	}

	/// The widest wave: how many chains can run at once.
	pub fn widest_wave(&self) -> usize {
		self.waves.iter().map(Vec::len).max().unwrap_or(0)
	}
}

fn sorted_unique(mut v: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
	v.sort_unstable();
	v.dedup();
	v
}

fn members_by_set(nodes: &[NodeDesc]) -> BTreeMap<u32, Vec<u32>> {
	let mut members: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
	for (i, n) in nodes.iter().enumerate() {
		for &s in &n.sets {
			members.entry(s).or_default().push(i as u32);
		}
	}
	members
}

fn producers_by_channel(nodes: &[NodeDesc]) -> BTreeMap<u32, Vec<u32>> {
	let mut producers: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
	for (i, n) in nodes.iter().enumerate() {
		for &ch in &n.produces {
			producers.entry(ch).or_default().push(i as u32);
		}
	}
	producers
}

/// Explicit edges among `nodes` (numbers local to the slice), from set ordering and data flow.
fn explicit_edges(nodes: &[NodeDesc]) -> Vec<(u32, u32)> {
	let members = members_by_set(nodes);
	let producers = producers_by_channel(nodes);
	let mut edges = Vec::new();
	for (i, n) in nodes.iter().enumerate() {
		let i = i as u32;
		for s in &n.before {
			edges
				.extend(members.get(s).into_iter().flatten().filter(|&&j| j != i).map(|&j| (i, j)));
		}
		for s in &n.after {
			edges
				.extend(members.get(s).into_iter().flatten().filter(|&&j| j != i).map(|&j| (j, i)));
		}
		for ch in &n.consumes {
			edges.extend(
				producers.get(ch).into_iter().flatten().filter(|&&p| p != i).map(|&p| (p, i)),
			);
		}
	}
	sorted_unique(edges)
}

/// The stable topological order: among the nodes that can go next, the lowest number first.
pub(crate) fn topological_order(
	n: usize,
	edges: &[(u32, u32)],
	names: &dyn Fn(u32) -> String,
) -> Result<Vec<u32>, PlanError> {
	let mut succ: Vec<Vec<u32>> = vec![Vec::new(); n];
	let mut indeg = vec![0u32; n];
	for &(a, b) in edges {
		succ[a as usize].push(b);
		indeg[b as usize] += 1;
	}
	let mut ready: BinaryHeap<Reverse<u32>> =
		(0..n as u32).filter(|&i| indeg[i as usize] == 0).map(Reverse).collect();
	let mut order = Vec::with_capacity(n);
	while let Some(Reverse(u)) = ready.pop() {
		order.push(u);
		for &v in &succ[u as usize] {
			indeg[v as usize] -= 1;
			if indeg[v as usize] == 0 {
				ready.push(Reverse(v));
			}
		}
	}
	if order.len() < n {
		let systems = (0..n as u32).filter(|&i| indeg[i as usize] > 0).map(names).collect();
		return Err(PlanError::OrderingCycle {
			systems,
		});
	}
	Ok(order)
}

fn positions(order: &[u32]) -> Vec<u32> {
	let mut pos = vec![0u32; order.len()];
	for (p, &node) in order.iter().enumerate() {
		pos[node as usize] = p as u32;
	}
	pos
}

/// Orders each conflicting pair as R does and merges them with the explicit edges.
fn final_edges(
	order: &[u32],
	explicit: Vec<(u32, u32)>,
	pairs: &[(u32, u32)],
) -> Vec<(u32, u32)> {
	let pos = positions(order);
	let mut all = explicit;
	all.extend(pairs.iter().map(|&(a, b)| {
		if pos[a as usize] < pos[b as usize] {
			(a, b)
		} else {
			(b, a)
		}
	}));
	sorted_unique(all)
}

/// Levels the nodes: a node goes one wave after the latest node it must follow.
fn waves_of(
	n: usize,
	order: &[u32],
	edges: &[(u32, u32)],
) -> Vec<Vec<u32>> {
	let mut succ: Vec<Vec<u32>> = vec![Vec::new(); n];
	for &(a, b) in edges {
		succ[a as usize].push(b);
	}
	let mut level = vec![0usize; n];
	for &u in order {
		for &v in &succ[u as usize] {
			level[v as usize] = level[v as usize].max(level[u as usize] + 1);
		}
	}
	let mut waves: Vec<Vec<u32>> = Vec::new();
	for &u in order {
		let l = level[u as usize];
		if waves.len() <= l {
			waves.resize(l + 1, Vec::new());
		}
		waves[l].push(u);
	}
	waves
}

/// What the chain builder needs of the transitively reduced edges: how many predecessors each node keeps,
/// and its successor when it keeps exactly one.
struct Reduced {
	preds: Vec<u32>,
	sole_succ: Vec<Option<u32>>,
}

/// Drops every edge that another path already implies. `edges` is sorted by source, so the targets of one
/// node are a contiguous run.
fn reduce_edges(
	n: usize,
	order: &[u32],
	edges: &[(u32, u32)],
) -> Reduced {
	let pos = positions(order);
	let words = n.div_ceil(64);
	// reach[u * words ..]: every node that can be reached from u
	let mut reach = vec![0u64; n * words];
	let mut reduced = Reduced {
		preds: vec![0; n],
		sole_succ: vec![None; n],
	};
	let mut kept = vec![0u32; n];
	let mut targets: Vec<u32> = Vec::new();
	for &u in order.iter().rev() {
		let start = edges.partition_point(|&(a, _)| a < u);
		let end = edges.partition_point(|&(a, _)| a <= u);
		targets.clear();
		targets.extend(edges[start..end].iter().map(|&(_, v)| v));
		targets.sort_unstable_by_key(|&v| pos[v as usize]);
		let row = u as usize * words;
		for &v in &targets {
			if reach[row + v as usize / 64] & (1 << (v % 64)) != 0 {
				continue;
			}
			reach[row + v as usize / 64] |= 1 << (v % 64);
			for w in 0..words {
				reach[row + w] |= reach[v as usize * words + w];
			}
			kept[u as usize] += 1;
			reduced.sole_succ[u as usize] = Some(v);
			reduced.preds[v as usize] += 1;
		}
		if kept[u as usize] != 1 {
			reduced.sole_succ[u as usize] = None;
		}
	}
	reduced
}

// pzr:opt D006 chains of per-entity passes fuse into one loop and independent systems share a wave; state equals the serial order (sim-determinism)
/// Fuses the chains of the reduced graph into tasks and levels the tasks into waves.
fn fuse_chains(
	n: usize,
	order: &[u32],
	edges: &[(u32, u32)],
	exclusive: &[bool],
) -> Tasks {
	let reduced = reduce_edges(n, order, edges);
	let mut chain_of = vec![u32::MAX; n];
	let mut chains: Vec<Vec<u32>> = Vec::new();
	for &head in order {
		if chain_of[head as usize] != u32::MAX {
			continue;
		}
		let index = chains.len() as u32;
		let mut chain = vec![head];
		chain_of[head as usize] = index;
		let mut last = head;
		while let Some(next) = reduced.sole_succ[last as usize] {
			let joins = reduced.preds[next as usize] == 1
				&& !exclusive[last as usize]
				&& !exclusive[next as usize];
			if !joins {
				break;
			}
			chain.push(next);
			chain_of[next as usize] = index;
			last = next;
		}
		chains.push(chain);
	}
	let mut chain_edges: Vec<(u32, u32)> = edges
		.iter()
		.map(|&(a, b)| (chain_of[a as usize], chain_of[b as usize]))
		.filter(|(a, b)| a != b)
		.collect();
	chain_edges.sort_unstable();
	chain_edges.dedup();
	let chain_order: Vec<u32> = (0..chains.len() as u32).collect();
	let waves = waves_of(chains.len(), &chain_order, &chain_edges);
	Tasks {
		chains,
		waves,
	}
}

fn finish_plan(
	n: usize,
	order: Vec<u32>,
	explicit: Vec<(u32, u32)>,
	pairs: &[(u32, u32)],
	exclusive: &[bool],
) -> StagePlan {
	let edges = final_edges(&order, explicit, pairs);
	let waves = waves_of(n, &order, &edges);
	let tasks = fuse_chains(n, &order, &edges, exclusive);
	StagePlan {
		n,
		order,
		edges,
		waves,
		tasks,
	}
}

fn conflicting_pairs(nodes: &[NodeDesc]) -> Vec<(u32, u32)> {
	let mut pairs = Vec::new();
	for i in 0..nodes.len() {
		for j in i + 1..nodes.len() {
			if nodes[i].access.conflicts(&nodes[j].access) {
				pairs.push((i as u32, j as u32));
			}
		}
	}
	pairs
}

/// The single planner over every system of the stage in one list: the reference the federated plan must equal.
#[cfg(test)]
pub(crate) fn plan_single(nodes: &[NodeDesc]) -> Result<StagePlan, PlanError> {
	let explicit = explicit_edges(nodes);
	let refs: Vec<&NodeDesc> = nodes.iter().collect();
	let order = reference_order(&refs, &explicit, &|i| nodes[i as usize].name.clone())?;
	let exclusive: Vec<bool> = nodes.iter().map(|n| n.access.is_exclusive()).collect();
	Ok(finish_plan(nodes.len(), order, explicit, &conflicting_pairs(nodes), &exclusive))
}

/// One plugin's systems in one stage, compiled on their own.
pub struct LocalGraph {
	nodes: Vec<NodeDesc>,
	/// Explicit and data edges among this plugin's own nodes (local numbers).
	edges: Vec<(u32, u32)>,
	/// Conflicting pairs among this plugin's own nodes (local numbers, a < b).
	pairs: Vec<(u32, u32)>,
	/// What the plugin touches in this stage, in union.
	summary: Access,
	/// Sets this plugin exports: set number to local members.
	sets: BTreeMap<u32, Vec<u32>>,
	/// Local nodes that name sets to go before or after.
	ordering: Vec<u32>,
	producers: Vec<(u32, u32)>,
	consumers: Vec<(u32, u32)>,
}

impl LocalGraph {
	pub fn compile(nodes: Vec<NodeDesc>) -> Self {
		let edges = explicit_edges(&nodes);
		let pairs = conflicting_pairs(&nodes);
		let mut summary = Access::default();
		let mut sets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
		let (mut ordering, mut producers, mut consumers) = (Vec::new(), Vec::new(), Vec::new());
		for (i, n) in nodes.iter().enumerate() {
			let i = i as u32;
			summary.merge_summary(&n.access);
			for &s in &n.sets {
				sets.entry(s).or_default().push(i);
			}
			if !n.before.is_empty() || !n.after.is_empty() {
				ordering.push(i);
			}
			producers.extend(n.produces.iter().map(|&c| (i, c)));
			consumers.extend(n.consumes.iter().map(|&c| (i, c)));
		}
		Self {
			nodes,
			edges,
			pairs,
			summary,
			sets,
			ordering,
			producers,
			consumers,
		}
	}
}

/// Where each plugin's nodes start in the global numbering.
struct Offsets(Vec<u32>);

impl Offsets {
	fn new(locals: &[LocalGraph]) -> Self {
		let mut starts = Vec::with_capacity(locals.len() + 1);
		let mut total = 0u32;
		for l in locals {
			starts.push(total);
			total += l.nodes.len() as u32;
		}
		starts.push(total);
		Self(starts)
	}

	fn total(&self) -> usize {
		*self.0.last().expect("offsets") as usize
	}

	fn plugin_of(
		&self,
		global: u32,
	) -> usize {
		self.0.partition_point(|&o| o <= global) - 1
	}

	fn global(
		&self,
		plugin: usize,
		local: u32,
	) -> u32 {
		self.0[plugin] + local
	}
}

/// The sets and producers that every plugin exports, by global node number.
struct Exports {
	set_members: BTreeMap<u32, Vec<u32>>,
	producers: BTreeMap<u32, Vec<u32>>,
}

fn collect_exports(
	locals: &[LocalGraph],
	offsets: &Offsets,
) -> Exports {
	let mut set_members: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
	let mut producers: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
	for (p, l) in locals.iter().enumerate() {
		for (&s, members) in &l.sets {
			set_members.entry(s).or_default().extend(members.iter().map(|&i| offsets.global(p, i)));
		}
		for &(i, ch) in &l.producers {
			producers.entry(ch).or_default().push(offsets.global(p, i));
		}
	}
	Exports {
		set_members,
		producers,
	}
}

/// Edges inside every plugin plus the ordering sets and handoffs that cross plugins.
fn all_explicit_edges(
	locals: &[LocalGraph],
	offsets: &Offsets,
	exports: &Exports,
) -> Vec<(u32, u32)> {
	let mut explicit: Vec<(u32, u32)> = Vec::new();
	for (p, l) in locals.iter().enumerate() {
		explicit.extend(l.edges.iter().map(|&(a, b)| (offsets.global(p, a), offsets.global(p, b))));
		for &i in &l.ordering {
			let g = offsets.global(p, i);
			let node = &l.nodes[i as usize];
			let foreign = |s: &u32| {
				exports
					.set_members
					.get(s)
					.into_iter()
					.flatten()
					.copied()
					.filter(move |&m| offsets.plugin_of(m) != p)
			};
			explicit.extend(node.before.iter().flat_map(foreign).map(|m| (g, m)));
			explicit.extend(node.after.iter().flat_map(foreign).map(|m| (m, g)));
		}
		for &(i, ch) in &l.consumers {
			let g = offsets.global(p, i);
			let foreign_producers = exports
				.producers
				.get(&ch)
				.into_iter()
				.flatten()
				.filter(|&&q| offsets.plugin_of(q) != p);
			explicit.extend(foreign_producers.map(|&q| (q, g)));
		}
	}
	sorted_unique(explicit)
}

/// Conflicts inside each plugin, and across plugins whose summaries conflict at all.
fn all_conflicts(
	locals: &[LocalGraph],
	offsets: &Offsets,
) -> Vec<(u32, u32)> {
	let mut pairs: Vec<(u32, u32)> = Vec::new();
	for (p, l) in locals.iter().enumerate() {
		pairs.extend(l.pairs.iter().map(|&(a, b)| (offsets.global(p, a), offsets.global(p, b))));
	}
	for p in 0..locals.len() {
		for q in p + 1..locals.len() {
			if !locals[p].summary.conflicts(&locals[q].summary) {
				continue;
			}
			for (a, na) in locals[p].nodes.iter().enumerate() {
				for (b, nb) in locals[q].nodes.iter().enumerate() {
					if na.access.conflicts(&nb.access) {
						pairs.push((offsets.global(p, a as u32), offsets.global(q, b as u32)));
					}
				}
			}
		}
	}
	pairs
}

/// What the master works out before ordering: the node numbering and the edges that cross plugins.
struct Joined {
	offsets: Offsets,
	explicit: Vec<(u32, u32)>,
}

fn join_locals(locals: &[LocalGraph]) -> Joined {
	let offsets = Offsets::new(locals);
	let exports = collect_exports(locals, &offsets);
	let explicit = all_explicit_edges(locals, &offsets, &exports);
	Joined {
		offsets,
		explicit,
	}
}

fn name_in(
	locals: &[LocalGraph],
	offsets: &Offsets,
	global: u32,
) -> String {
	let p = offsets.plugin_of(global);
	locals[p].nodes[(global - offsets.0[p]) as usize].name.clone()
}

/// The reference order R of the systems of these local graphs alone: what `plan_federated` uses when no system is a mod's.
pub(crate) fn reference_order_of(locals: &[LocalGraph]) -> Result<Vec<u32>, PlanError> {
	let joined = join_locals(locals);
	topological_order(joined.offsets.total(), &joined.explicit, &|g| {
		name_in(locals, &joined.offsets, g)
	})
}

/// The master: joins the local graphs of one stage with the edges and conflicts that cross plugins.
pub fn plan_federated(locals: &[LocalGraph]) -> Result<StagePlan, PlanError> {
	let Joined {
		offsets,
		explicit,
	} = join_locals(locals);
	let nodes: Vec<&NodeDesc> = locals.iter().flat_map(|l| &l.nodes).collect();
	let name_of = |g: u32| name_in(locals, &offsets, g);
	let order = reference_order(&nodes, &explicit, &name_of)?;
	let pairs = all_conflicts(locals, &offsets);
	let exclusive: Vec<bool> = nodes.iter().map(|n| n.access.is_exclusive()).collect();
	Ok(finish_plan(offsets.total(), order, explicit, &pairs, &exclusive))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn node(
		name: &str,
		writes: &[u32],
		sets: &[u32],
		before: &[u32],
		after: &[u32],
	) -> NodeDesc {
		let mut access = Access::default();
		writes.iter().for_each(|&c| access.write_component(c));
		NodeDesc {
			name: name.to_owned(),
			access,
			sets: sets.to_vec(),
			before: before.to_vec(),
			after: after.to_vec(),
			consumes: Vec::new(),
			produces: Vec::new(),
			is_mod: false,
			vanilla_slot: None,
		}
	}

	fn both_plans(specs: &[Vec<Vec<NodeDesc>>]) {
		for stage in specs {
			let flat: Vec<NodeDesc> = stage.iter().flatten().cloned().collect();
			let locals: Vec<LocalGraph> = stage.iter().cloned().map(LocalGraph::compile).collect();
			assert_eq!(plan_single(&flat), plan_federated(&locals));
		}
	}

	#[test]
	fn conflicts_are_ordered_by_the_reference_order_not_by_registration() {
		// plugin 0 holds the later system by set order, plugin 1 the earlier one; both write component 7
		let late = node("late", &[7], &[1], &[], &[0]);
		let early = node("early", &[7], &[0], &[1], &[]);
		let specs = vec![vec![vec![late], vec![early]]];
		both_plans(&specs);
		let locals: Vec<LocalGraph> = specs[0].iter().cloned().map(LocalGraph::compile).collect();
		let plan = plan_federated(&locals).expect("plan");
		assert_eq!(plan.order, vec![1, 0]);
		assert_eq!(plan.edges, vec![(1, 0)]);
		assert_eq!(plan.waves, vec![vec![1], vec![0]]);
	}

	#[test]
	fn an_ordering_cycle_names_its_systems() {
		let a = node("a", &[], &[0], &[1], &[]);
		let b = node("b", &[], &[1], &[0], &[]);
		let locals = vec![LocalGraph::compile(vec![a]), LocalGraph::compile(vec![b])];
		let error = plan_federated(&locals).expect_err("cycle");
		assert!(matches!(
			error,
			PlanError::OrderingCycle { systems } if systems == ["a", "b"]
		));
	}
}
