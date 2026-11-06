//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! The plan of one stage, built two ways from the same system descriptions: by one planner over all the
//! systems, or federated (each plugin compiles a local graph, a master stitches them). Both must give the
//! same reference order R, the same edges, the same fused tasks and the same waves.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use super::access::{Access, conflicts};
use super::bitset::BitSet;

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanError(pub String);

impl std::fmt::Display for PlanError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for PlanError {}

/// The plan of one stage. Node numbers are global: plugin by plugin, in registration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagePlan {
	pub n: usize,
	/// The reference order R.
	pub order: Vec<u32>,
	/// Explicit, data and conflict edges (conflicts oriented by R), sorted and unique.
	pub edges: Vec<(u32, u32)>,
	/// Fused chains of nodes, in order of their first node in R.
	pub tasks: Vec<Vec<u32>>,
	/// Task numbers by wave; a barrier separates waves.
	pub waves: Vec<Vec<u32>>,
}

impl StagePlan {
	/// Barriers a parallel run of the stage pays.
	pub fn sync_points(&self) -> usize {
		self.waves.len()
	}
}

fn sorted_unique(mut v: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
	v.sort_unstable();
	v.dedup();
	v
}

/// Explicit edges among `nodes` (indices local to the slice), from set ordering and data flow.
fn explicit_edges(nodes: &[NodeDesc]) -> Vec<(u32, u32)> {
	let mut members: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
	for (i, n) in nodes.iter().enumerate() {
		for &s in &n.sets {
			members.entry(s).or_default().push(i as u32);
		}
	}
	let mut edges = Vec::new();
	for (i, n) in nodes.iter().enumerate() {
		let i = i as u32;
		for s in &n.before {
			edges.extend(
				members
					.get(s)
					.into_iter()
					.flatten()
					.filter(|&&j| j != i)
					.map(|&j| (i, j)),
			);
		}
		for s in &n.after {
			edges.extend(
				members
					.get(s)
					.into_iter()
					.flatten()
					.filter(|&&j| j != i)
					.map(|&j| (j, i)),
			);
		}
	}
	let mut producers: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
	for (i, n) in nodes.iter().enumerate() {
		for &ch in &n.produces {
			producers.entry(ch).or_default().push(i as u32);
		}
	}
	for (i, n) in nodes.iter().enumerate() {
		for ch in &n.consumes {
			edges.extend(
				producers
					.get(ch)
					.into_iter()
					.flatten()
					.filter(|&&p| p != i as u32)
					.map(|&p| (p, i as u32)),
			);
		}
	}
	sorted_unique(edges)
}

/// The stable topological order: among the nodes that can go next, the lowest number first.
fn topological_order(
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
	let mut ready: BinaryHeap<Reverse<u32>> = (0..n as u32)
		.filter(|&i| indeg[i as usize] == 0)
		.map(Reverse)
		.collect();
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
		let stuck: Vec<_> = (0..n as u32)
			.filter(|&i| indeg[i as usize] > 0)
			.map(names)
			.collect();
		return Err(PlanError(format!(
			"ordering cycle among: {}",
			stuck.join(", ")
		)));
	}
	Ok(order)
}

/// Orders each conflicting pair as R does and merges them with the explicit edges.
fn final_edges(order: &[u32], explicit: Vec<(u32, u32)>, pairs: &[(u32, u32)]) -> Vec<(u32, u32)> {
	let mut pos = vec![0u32; order.len()];
	for (p, &node) in order.iter().enumerate() {
		pos[node as usize] = p as u32;
	}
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

/// Drops edges implied by longer paths, fuses chains, and levels the tasks into waves.
fn tasks_and_waves(
	n: usize,
	order: &[u32],
	edges: &[(u32, u32)],
	fuse: bool,
) -> (Vec<Vec<u32>>, Vec<Vec<u32>>) {
	let mut pos = vec![0u32; n];
	for (p, &node) in order.iter().enumerate() {
		pos[node as usize] = p as u32;
	}
	let mut succ: Vec<Vec<u32>> = vec![Vec::new(); n];
	for &(a, b) in edges {
		succ[a as usize].push(b);
	}
	for s in &mut succ {
		s.sort_unstable_by_key(|&v| pos[v as usize]);
	}
	// Transitive reduction, from the last node backwards. `reach[u]` holds every descendant of u.
	let mut reach: Vec<BitSet> = vec![BitSet::default(); n];
	let mut reduced: Vec<Vec<u32>> = vec![Vec::new(); n];
	for &u in order.iter().rev() {
		let mut acc = BitSet::default();
		for &v in &succ[u as usize] {
			if acc.contains(v) {
				continue;
			}
			reduced[u as usize].push(v);
			acc.insert(v);
			acc.union_with(&reach[v as usize]);
		}
		reach[u as usize] = acc;
	}
	let mut indeg = vec![0u32; n];
	let mut preds: Vec<Vec<u32>> = vec![Vec::new(); n];
	for (u, vs) in reduced.iter().enumerate() {
		for &v in vs {
			indeg[v as usize] += 1;
			preds[v as usize].push(u as u32);
		}
	}
	// Chains: a node with one successor that has one predecessor joins it.
	let mut task_of = vec![u32::MAX; n];
	let mut tasks: Vec<Vec<u32>> = Vec::new();
	for &u in order {
		if task_of[u as usize] != u32::MAX {
			continue;
		}
		let t = tasks.len() as u32;
		let mut chain = vec![u];
		task_of[u as usize] = t;
		let mut cur = u;
		while fuse && reduced[cur as usize].len() == 1 {
			let next = reduced[cur as usize][0];
			if indeg[next as usize] != 1 {
				break;
			}
			chain.push(next);
			task_of[next as usize] = t;
			cur = next;
		}
		tasks.push(chain);
	}
	let mut level = vec![0u32; tasks.len()];
	let mut waves: Vec<Vec<u32>> = Vec::new();
	for (t, chain) in tasks.iter().enumerate() {
		let first = chain[0] as usize;
		let l = preds[first]
			.iter()
			.map(|&p| level[task_of[p as usize] as usize] + 1)
			.max()
			.unwrap_or(0);
		level[t] = l;
		if waves.len() <= l as usize {
			waves.resize(l as usize + 1, Vec::new());
		}
		waves[l as usize].push(t as u32);
	}
	(tasks, waves)
}

fn finish_plan(
	n: usize,
	order: Vec<u32>,
	explicit: Vec<(u32, u32)>,
	pairs: &[(u32, u32)],
	fuse: bool,
) -> StagePlan {
	let edges = final_edges(&order, explicit, pairs);
	let (tasks, waves) = tasks_and_waves(n, &order, &edges, fuse);
	StagePlan {
		n,
		order,
		edges,
		tasks,
		waves,
	}
}

/// The single planner: every system of the stage in one list.
pub fn plan_single(nodes: &[&NodeDesc], kinds: &BitSet) -> Result<StagePlan, PlanError> {
	plan_single_opts(nodes, kinds, true)
}

/// As `plan_single`; `fuse` false keeps every system its own task (to price what fusion saves).
pub fn plan_single_opts(
	nodes: &[&NodeDesc],
	kinds: &BitSet,
	fuse: bool,
) -> Result<StagePlan, PlanError> {
	let n = nodes.len();
	let owned: Vec<NodeDesc> = nodes.iter().map(|&d| d.clone()).collect();
	let explicit = explicit_edges(&owned);
	let order = topological_order(n, &explicit, &|i| nodes[i as usize].name.clone())?;
	let mut pairs = Vec::new();
	for i in 0..n {
		for j in i + 1..n {
			if conflicts(&nodes[i].access, &nodes[j].access, kinds) {
				pairs.push((i as u32, j as u32));
			}
		}
	}
	Ok(finish_plan(n, order, explicit, &pairs, fuse))
}

// ---------------------------------------------------------------------------------------------------
// Federated

/// One plugin's systems in one stage, compiled on their own.
pub struct LocalGraph {
	pub plugin: u32,
	pub nodes: Vec<NodeDesc>,
	/// Explicit and data edges among this plugin's own nodes (local numbers).
	pub edges: Vec<(u32, u32)>,
	/// Conflicting pairs among this plugin's own nodes, unordered (local numbers, a < b).
	pub pairs: Vec<(u32, u32)>,
	/// What the plugin touches in this stage, in union.
	pub summary: Access,
	/// Sets this plugin exports: set number to local members.
	pub sets: BTreeMap<u32, Vec<u32>>,
	/// Local nodes that name sets to go before or after.
	pub ordering: Vec<u32>,
	pub producers: Vec<(u32, u32)>,
	pub consumers: Vec<(u32, u32)>,
}

impl LocalGraph {
	pub fn compile(plugin: u32, nodes: Vec<NodeDesc>, kinds: &BitSet) -> Self {
		let edges = explicit_edges(&nodes);
		let mut pairs = Vec::new();
		for i in 0..nodes.len() {
			for j in i + 1..nodes.len() {
				if conflicts(&nodes[i].access, &nodes[j].access, kinds) {
					pairs.push((i as u32, j as u32));
				}
			}
		}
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
			plugin,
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

/// The master: joins the local graphs with the edges and conflicts that cross plugins.
pub fn plan_federated(locals: &[LocalGraph], kinds: &BitSet) -> Result<StagePlan, PlanError> {
	plan_federated_opts(locals, kinds, true)
}

pub fn plan_federated_opts(
	locals: &[LocalGraph],
	kinds: &BitSet,
	fuse: bool,
) -> Result<StagePlan, PlanError> {
	let mut offset = Vec::with_capacity(locals.len() + 1);
	let mut total = 0u32;
	for l in locals {
		offset.push(total);
		total += l.nodes.len() as u32;
	}
	offset.push(total);
	let n = total as usize;
	let plugin_of = |g: u32| offset.partition_point(|&o| o <= g) - 1;
	let name_of = |g: u32| {
		let p = plugin_of(g);
		locals[p].nodes[(g - offset[p]) as usize].name.clone()
	};

	// Global views of what the plugins export, built in plugin order.
	let mut set_members: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
	let mut producers: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
	for (p, l) in locals.iter().enumerate() {
		for (&s, m) in &l.sets {
			set_members
				.entry(s)
				.or_default()
				.extend(m.iter().map(|&i| offset[p] + i));
		}
		for &(i, ch) in &l.producers {
			producers.entry(ch).or_default().push(offset[p] + i);
		}
	}

	let mut explicit: Vec<(u32, u32)> = Vec::new();
	for (p, l) in locals.iter().enumerate() {
		explicit.extend(l.edges.iter().map(|&(a, b)| (offset[p] + a, offset[p] + b)));
		for &i in &l.ordering {
			let g = offset[p] + i;
			let node = &l.nodes[i as usize];
			for s in &node.before {
				explicit.extend(
					set_members
						.get(s)
						.into_iter()
						.flatten()
						.filter(|&&m| plugin_of(m) != p)
						.map(|&m| (g, m)),
				);
			}
			for s in &node.after {
				explicit.extend(
					set_members
						.get(s)
						.into_iter()
						.flatten()
						.filter(|&&m| plugin_of(m) != p)
						.map(|&m| (m, g)),
				);
			}
		}
		for &(i, ch) in &l.consumers {
			let g = offset[p] + i;
			explicit.extend(
				producers
					.get(&ch)
					.into_iter()
					.flatten()
					.filter(|&&q| plugin_of(q) != p)
					.map(|&q| (q, g)),
			);
		}
	}
	let explicit = sorted_unique(explicit);
	let order = topological_order(n, &explicit, &name_of)?;

	let mut pairs: Vec<(u32, u32)> = Vec::new();
	for (p, l) in locals.iter().enumerate() {
		pairs.extend(l.pairs.iter().map(|&(a, b)| (offset[p] + a, offset[p] + b)));
	}
	for p in 0..locals.len() {
		for q in p + 1..locals.len() {
			if !locals[p].summary.may_conflict(&locals[q].summary) {
				continue;
			}
			for (a, na) in locals[p].nodes.iter().enumerate() {
				for (b, nb) in locals[q].nodes.iter().enumerate() {
					if conflicts(&na.access, &nb.access, kinds) {
						pairs.push((offset[p] + a as u32, offset[q] + b as u32));
					}
				}
			}
		}
	}
	Ok(finish_plan(n, order, explicit, &pairs, fuse))
}
