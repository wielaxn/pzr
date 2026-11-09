//! Which nodes of an animation state are active (animation-state AS11).

use pz_data_characters::animsets::AnimNode;

use super::conditions::{NodeNames, node_conditions_hold};
use crate::ecs::components::animation_variables::AnimationVariables;

/// The indices of the nodes that play, from the state's nodes in selection order (a larger condition priority first, at equal priority more
/// conditions first). The first node whose conditions pass is active; the walk goes on over the following nodes of the same priority and
/// number of conditions, each of which that passes is also active, and stops at the first node that is lower.
pub fn choose_nodes(
	nodes: &[AnimNode],
	variables: &AnimationVariables,
) -> Vec<usize> {
	let mut active: Vec<usize> = Vec::new();
	for (index, node) in nodes.iter().enumerate() {
		if let Some(best) = active.first().map(|first| &nodes[*first]) {
			let same_rank = node.condition_priority == best.condition_priority
				&& node.conditions.len() == best.conditions.len();
			if !same_rank {
				break;
			}
		}
		let names = NodeNames {
			this: &node.name,
			..NodeNames::default()
		};
		if node_conditions_hold(&node.conditions, variables, &names) {
			active.push(index);
		}
	}
	active
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data_characters::animsets::{NodeCondition, NodeConditionKind, NodeSpeed};

	fn node(
		name: &str,
		priority: i32,
		conditions: &[(&str, &str)],
	) -> AnimNode {
		AnimNode {
			name: name.into(),
			clip: "Clip".into(),
			priority: 5,
			condition_priority: priority,
			looped: true,
			blend_in: 0.0,
			blend_out: -1.0,
			speed: NodeSpeed::Scale(1.0),
			speed_random: (1.0, 1.0),
			alternate_clips: Vec::new(),
			random_advance: 0.0,
			scalar_x: None,
			scalar_y: None,
			conditions: conditions
				.iter()
				.map(|(variable, value)| NodeCondition {
					variable: (*variable).into(),
					kind: NodeConditionKind::Flag,
					value: (*value).into(),
				})
				.collect(),
			events: Vec::new(),
			transitions: Vec::new(),
			blend_entries: Vec::new(),
			blend_triangles: Vec::new(),
			bone_weights: Vec::new(),
			deferred_bone: "Translation_Data".into(),
			deferred_axis: "Y".into(),
			use_deferred_movement: true,
			use_deferred_rotation: false,
			deferred_rotation_scale: 1.0,
			sync_tracking: true,
			early_transition_out: false,
			reversed: false,
			max_torso_twist: 15.0,
			is_ragdoll: false,
		}
	}

	#[test]
	fn the_first_passing_node_wins_and_equals_play_with_it() {
		let mut variables = AnimationVariables::default();
		variables.set_flag("sneaking", true);
		// In selection order: the two-condition nodes come before the one-condition node.
		let nodes = [
			node("sneakAim", 0, &[("sneaking", "true"), ("aim", "true")]),
			node("sneakA", 0, &[("sneaking", "true"), ("aim", "false")]),
			node("sneakB", 0, &[("sneaking", "true"), ("aim", "false")]),
			node("plain", 0, &[("aim", "false")]),
		];
		assert_eq!(choose_nodes(&nodes, &variables), vec![1, 2]);
	}

	#[test]
	fn a_higher_condition_priority_stops_the_walk_for_lower_ones() {
		let variables = AnimationVariables::default();
		let nodes =
			[node("special", 1, &[("aim", "false")]), node("default", 0, &[("aim", "false")])];
		assert_eq!(choose_nodes(&nodes, &variables), vec![0]);
	}

	#[test]
	fn no_node_passes_gives_an_empty_list() {
		let variables = AnimationVariables::default();
		assert!(choose_nodes(&[node("never", 0, &[("aim", "true")])], &variables).is_empty());
	}
}
