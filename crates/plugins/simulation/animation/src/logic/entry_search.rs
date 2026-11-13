//! The entries a node is made through (animation-state AS30).

use pz_data_characters::animsets::NodeTransition;

use super::conditions::{NodeNames, node_conditions_hold};
use super::layer_update::LayerChanges;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::resources::kind_animation::KindAnimation;
use crate::types::{FoundEntry, Layer};

/// A node of an animator: its layer and its place in the layer.
pub type Spot = (usize, usize);

/// AS30: after every layer has its nodes (and before any weight moves), every node made in this update is tried against every outgoing node
/// of another definition. The entry found for a pair is kept by both nodes, the made one as its entry in and the outgoing one as its entry
/// out; a later one replaces an earlier one, so the last found wins for each node.
///
/// Returns the nodes made in this update, which the caller starts the clips of their entries for.
pub fn find_entries(
	layers: &mut [Layer],
	kind: &KindAnimation,
	variables: &AnimationVariables,
	changes: &[LayerChanges],
) -> Vec<Spot> {
	let made = made_nodes(layers, changes);
	let outgoing = outgoing_nodes(layers, changes);
	for &new in &made {
		for &old in &outgoing {
			if same_definition(layers, new, old) {
				continue;
			}
			if let Some(entry) = first_entry_naming(layers, kind, variables, old, new) {
				keep_entry(layers, old, new, entry);
			}
		}
	}
	made
}

/// The nodes created in this update, layers in order and in each layer in the order they were made; a node definition once. A node chosen
/// again is not made.
fn made_nodes(
	layers: &[Layer],
	changes: &[LayerChanges],
) -> Vec<Spot> {
	let all = changes
		.iter()
		.enumerate()
		.flat_map(|(layer, change)| change.entering.iter().map(move |&place| (layer, place)));
	one_of_each_definition(layers, all)
}

/// The nodes that give way: in the root layer the nodes that were active in the update before and are not now, in every other layer every
/// live node whose layer's state was set to another state (or to none) since it was made, in every update until it is removed.
fn outgoing_nodes(
	layers: &[Layer],
	changes: &[LayerChanges],
) -> Vec<Spot> {
	let root = changes
		.first()
		.into_iter()
		.flat_map(|change| change.leaving.iter().map(|&place| (0, place)));
	let handed_over = layers.iter().enumerate().skip(1).flat_map(|(layer, nodes)| {
		nodes
			.nodes
			.iter()
			.enumerate()
			.filter(|(_, live)| live.handed_over)
			.map(move |(place, _)| (layer, place))
	});
	one_of_each_definition(layers, root.chain(handed_over))
}

fn one_of_each_definition(
	layers: &[Layer],
	spots: impl Iterator<Item = Spot>,
) -> Vec<Spot> {
	let mut kept: Vec<Spot> = Vec::new();
	for spot in spots {
		if !kept.iter().any(|&other| same_definition(layers, spot, other)) {
			kept.push(spot);
		}
	}
	kept
}

fn same_definition(
	layers: &[Layer],
	a: Spot,
	b: Spot,
) -> bool {
	let (a, b) = (&layers[a.0].nodes[a.1], &layers[b.0].nodes[b.1]);
	a.node == b.node && a.state.eq_ignore_ascii_case(&b.state)
}

/// The first entry of the outgoing node's list whose target is the new node's name (ignoring case) and whose conditions pass now.
fn first_entry_naming(
	layers: &[Layer],
	kind: &KindAnimation,
	variables: &AnimationVariables,
	old: Spot,
	new: Spot,
) -> Option<NodeTransition> {
	let outgoing = &layers[old.0].nodes[old.1];
	let node = kind.node(&outgoing.state, outgoing.node)?;
	let target_name = &layers[new.0].nodes[new.1].name;
	let names = NodeNames {
		this: &node.name,
		source: &node.name,
		target: target_name,
	};
	node.transitions
		.iter()
		.find(|entry| {
			entry.target.eq_ignore_ascii_case(target_name)
				&& node_conditions_hold(&entry.conditions, variables, &names)
		})
		.cloned()
}

fn keep_entry(
	layers: &mut [Layer],
	old: Spot,
	new: Spot,
	transition: NodeTransition,
) {
	let outgoing = &layers[old.0].nodes[old.1];
	let found = FoundEntry {
		transition,
		source_state: outgoing.state.clone(),
		source_node: outgoing.node,
	};
	layers[old.0].nodes[old.1].entry_out = Some(found.clone());
	layers[new.0].nodes[new.1].entry_in = Some(found);
}
