//! The load order of one session: the vanilla game, the modules and the workshop mods in one list (spec/mods/pzr-layout.md PM3.2), computed by
//! the shared function of `pz-content`.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use pz_content::mods::order::{
	DroppedEdge, Requirements, SoftEdge, apply_soft_edges, place_by_requirements,
};

use super::state::WorkshopMod;
use crate::manifest::{Manifest, NodeName, VANILLA};

/// What the order is made of.
pub(super) struct OrderView<'a> {
	/// The modules that can run, by namespace.
	pub modules: &'a BTreeMap<String, &'a Manifest>,
	/// The vanilla node is in the list (the shim is usable and not off).
	pub vanilla_present: bool,
	/// The workshop mods load (the vanilla game runs).
	pub workshop: &'a [WorkshopMod],
	pub builtin: &'a HashSet<String>,
	/// The player's modules in the player's order.
	pub player_order: &'a [String],
}

/// The node id of a workshop mod in the one list.
fn mod_node(id: &str) -> String {
	NodeName::Mod(id.to_owned()).written()
}

/// The load order and the soft edges that were dropped.
pub(super) fn compute_order(view: &OrderView<'_>) -> (Vec<NodeName>, Vec<DroppedEdge>) {
	let requested = requested_nodes(view);
	let table = NodeTable { view };
	let placed = place_by_requirements(&requested, &table);
	let ordered = apply_soft_edges(&placed, &table.hard_edges(&placed), &soft_edges(view));
	let nodes = ordered.order.iter().map(|id| node_of(id)).collect();
	(nodes, ordered.dropped)
}

/// The requested nodes in the order of the default slots: `vanilla`, the built-in modules, the player's modules, the workshop mods.
fn requested_nodes(view: &OrderView<'_>) -> Vec<String> {
	let mut requested = Vec::new();
	if view.vanilla_present {
		requested.push(VANILLA.to_owned());
	}
	let (builtin, others): (Vec<&String>, Vec<&String>) = view
		.modules
		.keys()
		.partition(|namespace| view.builtin.contains(*namespace));
	requested.extend(builtin.into_iter().cloned());
	let listed: Vec<&String> = view
		.player_order
		.iter()
		.filter(|namespace| others.contains(namespace))
		.collect();
	requested.extend(listed.iter().map(|n| (*n).clone()));
	requested.extend(
		others
			.into_iter()
			.filter(|namespace| !listed.contains(namespace))
			.cloned(),
	);
	requested.extend(view.workshop.iter().map(|m| mod_node(&m.id)));
	requested
}

fn node_of(id: &str) -> NodeName {
	if id == VANILLA {
		NodeName::Vanilla
	} else if let Some(mod_id) = id.strip_prefix("mod:") {
		NodeName::Mod(mod_id.to_owned())
	} else {
		NodeName::Module(id.to_owned())
	}
}

struct NodeTable<'a> {
	view: &'a OrderView<'a>,
}

impl NodeTable<'_> {
	/// Hard edges (a requirement loads first) among the placed nodes.
	fn hard_edges(&self, placed: &[String]) -> Vec<(String, String)> {
		let present: BTreeSet<&str> = placed.iter().map(String::as_str).collect();
		placed
			.iter()
			.flat_map(|node| {
				self.requirements(node)
					.into_iter()
					.flatten()
					.filter(|required| present.contains(required.as_str()))
					.map(|required| (required, node.clone()))
					.collect::<Vec<_>>()
			})
			.collect()
	}
}

impl Requirements for NodeTable<'_> {
	fn is_ignored(&self, _id: &str) -> bool {
		false
	}

	fn requirements(&self, id: &str) -> Option<Vec<String>> {
		match node_of(id) {
			NodeName::Vanilla => self.view.vanilla_present.then(Vec::new),
			NodeName::Module(namespace) => {
				let manifest = self.view.modules.get(&namespace)?;
				Some(
					manifest
						.dependencies
						.iter()
						.filter(|d| d.namespace != VANILLA || self.view.vanilla_present)
						.map(|d| d.namespace.clone())
						.collect(),
				)
			}
			NodeName::Mod(mod_id) => {
				let workshop = self.view.workshop.iter().find(|m| m.id == mod_id)?;
				Some(workshop.requires.iter().map(|r| mod_node(r)).collect())
			}
		}
	}
}

/// The soft edges of every module: `[order] before` and `after`, and the optional dependencies (which only order).
fn soft_edges(view: &OrderView<'_>) -> Vec<SoftEdge> {
	let mut edges = Vec::new();
	for (namespace, manifest) in view.modules {
		for other in &manifest.order.before {
			edges.push(edge(namespace, namespace, &other.written()));
		}
		for other in &manifest.order.after {
			edges.push(edge(namespace, &other.written(), namespace));
		}
		for optional in &manifest.optional_dependencies {
			edges.push(edge(namespace, optional, namespace));
		}
	}
	edges
}

fn edge(declared_by: &str, first: &str, second: &str) -> SoftEdge {
	SoftEdge {
		first: first.to_owned(),
		second: second.to_owned(),
		declared_by: declared_by.to_owned(),
	}
}
