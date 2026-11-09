//! An animation set: the animation states of one kind of character and their nodes (spec `spec/data/anim-sets.md` A1,
//! `spec/render/animation-state.md` AS1, AS11).

use std::collections::HashMap;

use super::XmlTree;
use super::anim_node::AnimNode;

/// The nodes of one animation state (a sub-folder of the set), in selection order (AS11).
#[derive(Debug, Clone, Default)]
pub struct AnimState {
	pub name: String,
	/// The playable nodes: a larger node condition priority first, at equal priority more conditions first, then in file order.
	pub nodes: Vec<AnimNode>,
}

/// The animation states of one set folder of `media/AnimSets`, by name ignoring case.
#[derive(Debug, Clone, Default)]
pub struct AnimSet {
	pub name: String,
	states: HashMap<String, AnimState>,
	/// Node files that could not be resolved (an include or extends that fails).
	pub unresolved: Vec<String>,
}

impl AnimSet {
	/// Reads the set `set` from a tree of the `media/AnimSets` folder (paths like `player/idle/Idle.xml`). Node files at any depth below
	/// a state folder belong to the state (AS1); files directly in the set folder are templates and are not nodes of a state.
	pub fn read(tree: &XmlTree, set: &str) -> AnimSet {
		let prefix = format!("{set}/");
		let mut paths: Vec<&String> = tree
			.files
			.keys()
			.filter(|path| path.starts_with(&prefix))
			.collect();
		paths.sort_by_key(|path| path.to_ascii_lowercase());
		let mut result = AnimSet {
			name: set.to_owned(),
			..AnimSet::default()
		};
		for path in paths {
			let Some((state_name, _)) = path[prefix.len()..].split_once('/') else {
				continue;
			};
			let Some(root) = tree.resolved(path) else {
				result.unresolved.push(path.clone());
				continue;
			};
			if root.tag != "animNode" {
				continue;
			}
			let node = AnimNode::read(&root);
			if !node.is_abstract() {
				result.state_mut(state_name).nodes.push(node);
			}
		}
		result
			.states
			.values_mut()
			.for_each(|state| order_for_selection(&mut state.nodes));
		result
	}

	fn state_mut(&mut self, name: &str) -> &mut AnimState {
		self.states
			.entry(name.to_ascii_lowercase())
			.or_insert_with(|| AnimState {
				name: name.to_owned(),
				nodes: Vec::new(),
			})
	}

	/// The animation state of that name, ignoring case.
	pub fn state(&self, name: &str) -> Option<&AnimState> {
		self.states.get(&name.to_ascii_lowercase())
	}

	/// How many animation states the set has.
	pub fn state_count(&self) -> usize {
		self.states.len()
	}

	/// How many playable nodes the set has in all its states.
	pub fn node_count(&self) -> usize {
		self.states.values().map(|state| state.nodes.len()).sum()
	}
}

/// AS11: stable sort, larger condition priority first, at equal priority more conditions first.
fn order_for_selection(nodes: &mut [AnimNode]) {
	nodes.sort_by(|a, b| {
		b.condition_priority
			.cmp(&a.condition_priority)
			.then(b.conditions.len().cmp(&a.conditions.len()))
	});
}
