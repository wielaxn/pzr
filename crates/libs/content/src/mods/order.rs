//! The load order of the mods, the vanilla game and the pzr modules: ONE function (spec/mods/pzr-layout.md PM3.2), shared by the mod manager and
//! the module loader.
//!
//! Step 1, [`place_by_requirements`], is the measured rule of the workshop mods (`spec/mods/load-rules.md` E-R1, E-R2; `spec/data/mods-layout.md`
//! E2 and E3): each requested id after its requirements, once, at its first position. Step 2, [`apply_soft_edges`], is the new part: a stable
//! topological sort over soft edges whose priority is the position of step 1. With no soft edge it returns step 1 unchanged, so for the workshop
//! mods alone the order is the measured one.

use std::collections::{HashMap, HashSet};

/// What step 1 asks about the nodes. Ids are the nodes' names; the placement never looks inside a node.
pub trait Requirements {
	/// An id the placement skips without a message (an empty id; the example mod).
	fn is_ignored(&self, id: &str) -> bool;

	/// The requirements of a node in the order they are written, or `None` when the node cannot be enabled (it does not exist, or it is
	/// unavailable).
	fn requirements(&self, id: &str) -> Option<Vec<String>>;
}

/// Step 1: the enabled list for the requested ids. A node that is missing or unavailable is dropped; when one of a node's requirements fails
/// the node is not enabled (the requirements enabled before the failing one stay). A requirement cycle is not followed: it is cut at the node
/// being enabled (the original runs out of stack there, `mods-layout.md` E4).
pub fn place_by_requirements(requested: &[String], source: &dyn Requirements) -> Vec<String> {
	let mut placement = Placement {
		source,
		enabled: Vec::new(),
		in_progress: Vec::new(),
	};
	for id in requested {
		placement.enable(id);
	}
	placement.enabled
}

struct Placement<'a> {
	source: &'a dyn Requirements,
	enabled: Vec<String>,
	in_progress: Vec<String>,
}

impl Placement<'_> {
	fn enable(&mut self, id: &str) -> bool {
		if self.source.is_ignored(id)
			|| self.enabled.iter().any(|e| e == id)
			|| self.in_progress.iter().any(|p| p == id)
		{
			return true;
		}
		let Some(requirements) = self.source.requirements(id) else {
			return false;
		};
		self.in_progress.push(id.to_owned());
		let all_enabled = requirements.iter().all(|required| self.enable(required));
		self.in_progress.pop();
		if all_enabled {
			self.enabled.push(id.to_owned());
		}
		all_enabled
	}
}

/// A soft edge: `first` loads before `second`. `declared_by` is the node whose manifest wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftEdge {
	pub first: String,
	pub second: String,
	pub declared_by: String,
}

/// A soft edge that was dropped because it closes a cycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedEdge {
	pub edge: SoftEdge,
}

impl DroppedEdge {
	/// The log line naming both nodes.
	pub fn line(&self) -> String {
		format!(
			"order: {} asks to load {} before {}, which would close a cycle; the request is dropped",
			self.edge.declared_by, self.edge.first, self.edge.second
		)
	}
}

/// What step 2 gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ordered {
	pub order: Vec<String>,
	pub dropped: Vec<DroppedEdge>,
}

/// Step 2: `placed` (the result of step 1) sorted so that every soft edge between two placed nodes holds. `hard_edges` are the requirement pairs
/// `(first, second)` that must keep holding. An edge that names a node that is not placed has no effect. An edge that would close a cycle is
/// dropped, the ones declared by nodes placed earlier are kept first, so the node placed later loses its request. With no soft edge the order
/// is returned as it came.
// pzr:ext D1381 modules add soft before and after edges to the load order; with none the mods keep the measured order
pub fn apply_soft_edges(
	placed: &[String],
	hard_edges: &[(String, String)],
	soft_edges: &[SoftEdge],
) -> Ordered {
	if soft_edges.is_empty() {
		return Ordered {
			order: placed.to_vec(),
			dropped: Vec::new(),
		};
	}
	let position: HashMap<&str, usize> = placed
		.iter()
		.enumerate()
		.map(|(at, id)| (id.as_str(), at))
		.collect();
	let mut graph = Graph::new(placed.len());
	for (first, second) in hard_edges {
		if let (Some(&a), Some(&b)) = (position.get(first.as_str()), position.get(second.as_str()))
		{
			graph.add_unless_cycle(a, b);
		}
	}
	let mut dropped = Vec::new();
	for edge in edges_by_declarer_position(soft_edges, &position) {
		let (Some(&a), Some(&b)) = (
			position.get(edge.first.as_str()),
			position.get(edge.second.as_str()),
		) else {
			continue;
		};
		if !graph.add_unless_cycle(a, b) {
			dropped.push(DroppedEdge { edge: edge.clone() });
		}
	}
	let order = graph
		.stable_order()
		.into_iter()
		.map(|at| placed[at].clone())
		.collect();
	Ordered { order, dropped }
}

/// The soft edges sorted by the step-1 position of the node that declared them (declaration order inside one node).
fn edges_by_declarer_position<'a>(
	soft_edges: &'a [SoftEdge],
	position: &HashMap<&str, usize>,
) -> Vec<&'a SoftEdge> {
	let mut edges: Vec<&SoftEdge> = soft_edges.iter().collect();
	edges.sort_by_key(|edge| {
		position
			.get(edge.declared_by.as_str())
			.copied()
			.unwrap_or(usize::MAX)
	});
	edges
}

/// A directed graph over the positions of step 1.
struct Graph {
	after: Vec<Vec<usize>>,
}

impl Graph {
	fn new(size: usize) -> Graph {
		Graph {
			after: vec![Vec::new(); size],
		}
	}

	/// Adds `first -> second` unless it would close a cycle; says whether it was added.
	fn add_unless_cycle(&mut self, first: usize, second: usize) -> bool {
		if first == second || self.reaches(second, first) {
			return false;
		}
		if !self.after[first].contains(&second) {
			self.after[first].push(second);
		}
		true
	}

	fn reaches(&self, from: usize, target: usize) -> bool {
		let mut seen = HashSet::new();
		let mut stack = vec![from];
		while let Some(node) = stack.pop() {
			if node == target {
				return true;
			}
			if seen.insert(node) {
				stack.extend(&self.after[node]);
			}
		}
		false
	}

	/// The topological order that always takes the available node of the lowest position.
	fn stable_order(&self) -> Vec<usize> {
		let mut waiting = vec![0usize; self.after.len()];
		for successors in &self.after {
			for &node in successors {
				waiting[node] += 1;
			}
		}
		let mut ready: std::collections::BTreeSet<usize> = (0..self.after.len())
			.filter(|&node| waiting[node] == 0)
			.collect();
		let mut order = Vec::with_capacity(self.after.len());
		while let Some(node) = ready.pop_first() {
			order.push(node);
			for &next in &self.after[node] {
				waiting[next] -= 1;
				if waiting[next] == 0 {
					ready.insert(next);
				}
			}
		}
		order
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn names(list: &[&str]) -> Vec<String> {
		list.iter().map(|s| (*s).to_owned()).collect()
	}

	fn edge(first: &str, second: &str, declared_by: &str) -> SoftEdge {
		SoftEdge {
			first: first.to_owned(),
			second: second.to_owned(),
			declared_by: declared_by.to_owned(),
		}
	}

	#[test]
	fn no_soft_edge_returns_the_placement_unchanged() {
		let placed = names(&["c", "a", "b"]);
		let ordered = apply_soft_edges(&placed, &[("a".into(), "b".into())], &[]);
		assert_eq!(ordered.order, placed);
		assert!(ordered.dropped.is_empty());
	}

	#[test]
	fn a_soft_edge_moves_only_what_it_must() {
		let placed = names(&["vanilla", "m", "x", "y"]);
		let ordered = apply_soft_edges(&placed, &[], &[edge("y", "m", "m")]);
		assert_eq!(ordered.order, ["vanilla", "x", "y", "m"]);
	}

	#[test]
	fn an_edge_that_closes_a_cycle_is_dropped_from_the_node_placed_later() {
		let placed = names(&["a", "b"]);
		let edges = [edge("b", "a", "a"), edge("a", "b", "b")];
		let ordered = apply_soft_edges(&placed, &[], &edges);
		assert_eq!(ordered.order, ["b", "a"]);
		assert_eq!(ordered.dropped.len(), 1);
		assert_eq!(ordered.dropped[0].edge.declared_by, "b");
	}

	#[test]
	fn an_edge_that_names_a_node_that_is_not_placed_has_no_effect() {
		let placed = names(&["a", "b"]);
		let ordered = apply_soft_edges(&placed, &[], &[edge("ghost", "a", "a")]);
		assert_eq!(ordered.order, ["a", "b"]);
		assert!(ordered.dropped.is_empty());
	}
}
