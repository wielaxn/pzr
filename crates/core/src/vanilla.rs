//! Partial Rust port of the author's own engine (C++).
//!
//! Mods and the order of the vanilla systems (ecs.md section 41). The relative order of two vanilla systems depends on the vanilla
//! systems alone: adding a mod can add constraints that involve its own systems and can never reorder one vanilla system against
//! another. A plugin added after `App::begin_mods` is a mod plugin; everything added before is vanilla.
//!
//! The rule has two halves. When the app is finished, the vanilla systems of each stage are planned alone and every one gets its place
//! in that order (its slot; a replacement takes the slot of the system it replaces). The planner then orders all systems of the stage
//! with one more chain of edges, from each slot to the next, so the mod systems fall into the gaps their own edges and conflicts ask
//! for, and a mod whose edges cannot fit is refused with `PlanError::ModReordersVanilla`.

use std::collections::VecDeque;

use crate::graph::{LocalGraph, NodeDesc, PlanError, reference_order_of, topological_order};
use crate::plugin::Entry;

/// Gives every vanilla system of every stage its place in the order the vanilla systems have alone. Does nothing for a stage without
/// a mod system.
pub(crate) fn assign_vanilla_slots(entries: &mut [Vec<Vec<Entry>>]) -> Result<(), PlanError> {
	for stage in entries {
		if stage.iter().flatten().any(|entry| entry.is_mod) {
			assign_slots_in(stage)?;
		}
	}
	Ok(())
}

fn assign_slots_in(stage: &mut [Vec<Entry>]) -> Result<(), PlanError> {
	let vanilla_places: Vec<(usize, usize)> = stage
		.iter()
		.enumerate()
		.flat_map(|(p, plugin)| (0..plugin.len()).map(move |i| (p, i)))
		.filter(|&(p, i)| !stage[p][i].is_mod)
		.collect();
	let locals: Vec<LocalGraph> = stage
		.iter()
		.map(|plugin| {
			LocalGraph::compile(
				plugin.iter().filter(|entry| !entry.is_mod).map(Entry::desc).collect(),
			)
		})
		.collect();
	let order = reference_order_of(&locals)?;
	for (slot, &compact) in order.iter().enumerate() {
		let (p, i) = vanilla_places[compact as usize];
		stage[p][i].vanilla_slot = Some(slot as u32);
	}
	// A replacement takes the slot of what it replaces, not the one it would have had on its own.
	for entry in stage.iter_mut().flatten().filter(|entry| !entry.replaces.is_empty()) {
		entry.vanilla_slot = None;
	}
	Ok(())
}

// pzr:dev D035 mod systems are placed around the vanilla order, never inside it; an ordering that would move a vanilla system is refused
/// The reference order R of one stage. Without mod systems it is the stable topological order of the explicit edges. With them, the
/// systems that hold a vanilla slot are kept in slot order as well, and the mod systems fall where their edges put them.
pub(crate) fn reference_order(
	nodes: &[&NodeDesc],
	explicit: &[(u32, u32)],
	name_of: &dyn Fn(u32) -> String,
) -> Result<Vec<u32>, PlanError> {
	let order = topological_order(nodes.len(), explicit, name_of)?;
	if !nodes.iter().any(|node| node.is_mod) {
		return Ok(order);
	}
	let chain = slot_chain(nodes);
	let mut edges = explicit.to_vec();
	edges.extend(&chain);
	topological_order(nodes.len(), &edges, name_of)
		.map_err(|error| mod_reordering(nodes, &edges, &chain, name_of).unwrap_or(error))
}

/// An edge from each system with a vanilla slot to the one with the next slot.
fn slot_chain(nodes: &[&NodeDesc]) -> Vec<(u32, u32)> {
	let mut slotted: Vec<(u32, u32)> = nodes
		.iter()
		.enumerate()
		.filter_map(|(g, node)| node.vanilla_slot.map(|slot| (slot, g as u32)))
		.collect();
	slotted.sort_unstable();
	slotted.windows(2).map(|pair| (pair[0].1, pair[1].1)).collect()
}

/// Why the chain made a ring: a pair of neighbouring slots whose systems the other edges want the other way round, and the mod
/// system on the way from the later one back to the earlier one.
fn mod_reordering(
	nodes: &[&NodeDesc],
	edges: &[(u32, u32)],
	chain: &[(u32, u32)],
	name_of: &dyn Fn(u32) -> String,
) -> Option<PlanError> {
	let mut successors: Vec<Vec<u32>> = vec![Vec::new(); nodes.len()];
	for &(a, b) in edges {
		successors[a as usize].push(b);
	}
	chain.iter().find_map(|&(earlier, later)| {
		let path = path_between(&successors, later, earlier)?;
		let (inside, ends) = (&path[1..path.len() - 1], [path[0], earlier]);
		let culprit = inside.iter().chain(&ends).find(|&&g| nodes[g as usize].is_mod)?;
		Some(PlanError::ModReordersVanilla {
			system: name_of(*culprit),
			first: name_of(earlier),
			second: name_of(later),
		})
	})
}

/// A shortest path of edges from `from` to `to`, both included.
fn path_between(
	successors: &[Vec<u32>],
	from: u32,
	to: u32,
) -> Option<Vec<u32>> {
	let mut came_from: Vec<Option<u32>> = vec![None; successors.len()];
	let mut queue = VecDeque::from([from]);
	while let Some(node) = queue.pop_front() {
		if node == to {
			let mut path = vec![to];
			while let Some(previous) = came_from[*path.last()? as usize] {
				path.push(previous);
			}
			path.reverse();
			return Some(path);
		}
		for &next in &successors[node as usize] {
			if next != from && came_from[next as usize].is_none() {
				came_from[next as usize] = Some(node);
				queue.push_back(next);
			}
		}
	}
	None
}
