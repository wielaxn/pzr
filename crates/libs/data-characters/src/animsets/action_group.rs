//! An action group: the states of one kind of character and how they lead to each other (spec `spec/data/anim-sets.md` A2, G1).

use std::collections::HashMap;

use pz_data::xml::Element;

use super::XmlTree;
use super::action_state::ActionState;
use super::action_transition::{is_true, read_transitions};

/// The folder of a group inside the action groups tree is its name; this is the file that names the initial state.
const GROUP_FILE: &str = "actionGroup.xml";

/// The states of one action group (`media/actiongroups/<name>`), by name ignoring case.
#[derive(Debug, Clone, Default)]
pub struct ActionGroup {
	pub name: String,
	/// The state a character starts in.
	pub initial: String,
	states: Vec<ActionState>,
	by_name: HashMap<String, usize>,
	/// Files of the group that could not be resolved (a missing include), with the reason.
	pub unresolved: Vec<String>,
}

impl ActionGroup {
	/// Reads the group `group` from a tree of the `media/actiongroups` folder (paths like `player/idle/to_run.xml`). `None` when the
	/// group has no `actionGroup.xml`.
	pub fn read(tree: &XmlTree, group: &str) -> Option<ActionGroup> {
		let prefix = format!("{group}/");
		let initial = tree
			.resolved(&format!("{prefix}{GROUP_FILE}"))?
			.child("initial")?
			.text
			.trim()
			.to_owned();
		let mut result = ActionGroup {
			name: group.to_owned(),
			initial,
			..ActionGroup::default()
		};
		let mut folders: Vec<&str> = tree
			.files
			.keys()
			.filter_map(|path| state_folder(path, &prefix))
			.collect();
		folders.sort_unstable_by_key(|name| name.to_ascii_lowercase());
		folders.dedup();
		for folder in folders {
			let state = read_state(tree, &prefix, folder, &mut result.unresolved);
			result.add(state);
		}
		Some(result)
	}

	fn add(&mut self, state: ActionState) {
		self.by_name
			.insert(state.name.to_ascii_lowercase(), self.states.len());
		self.states.push(state);
	}

	/// The state of that name, ignoring case.
	pub fn state(&self, name: &str) -> Option<&ActionState> {
		self.by_name
			.get(&name.to_ascii_lowercase())
			.map(|index| &self.states[*index])
	}

	pub fn states(&self) -> &[ActionState] {
		&self.states
	}
}

/// The state folder a path below the group lies in, when it is a file of a state (`<group>/<state>/<file>.xml`).
fn state_folder<'a>(path: &'a str, prefix: &str) -> Option<&'a str> {
	let rest = path.strip_prefix(prefix)?;
	let (folder, file) = rest.split_once('/')?;
	(!file.contains('/')).then_some(folder)
}

/// G1: every file of the state's folder, sorted by file name, is a state description, a transition list or a tag list.
fn read_state(
	tree: &XmlTree,
	prefix: &str,
	folder: &str,
	unresolved: &mut Vec<String>,
) -> ActionState {
	let mut state = ActionState {
		name: folder.to_owned(),
		..ActionState::default()
	};
	let folder_prefix = format!("{prefix}{folder}/");
	let mut files: Vec<&String> = tree
		.files
		.keys()
		.filter(|path| {
			path.starts_with(&folder_prefix) && !path[folder_prefix.len()..].contains('/')
		})
		.collect();
	files.sort_by_key(|path| path.to_ascii_lowercase());
	for path in files {
		match tree.resolved(path) {
			Some(root) => read_file(&mut state, &root),
			None => unresolved.push(path.clone()),
		}
	}
	// G1: a transition to the state itself is dropped; then the list is sorted.
	// pzr:dev D095 the order of an action state's transitions is a larger condition priority first, then more conditions first, then file order; the spec says ascending priority and file order, which cannot make `idle` reach `run` without passing `movement` as the trace does (unconfirmed, QUESTIONS anim.state.order.001)
	let own_name = state.name.clone();
	state
		.transitions
		.retain(|transition| !transition.target.eq_ignore_ascii_case(&own_name));
	state.transitions.sort_by(|a, b| {
		b.condition_priority
			.cmp(&a.condition_priority)
			.then(b.conditions.len().cmp(&a.conditions.len()))
	});
	state
}

fn read_file(state: &mut ActionState, root: &Element) {
	match root.tag.as_str() {
		"ActionState" => read_state_flags(state, root),
		"transition" | "transitions" => state.transitions.extend(read_transitions(root)),
		"tags" => state.tags.extend(tag_texts(root)),
		"childTags" => state.child_tags.extend(tag_texts(root)),
		_ => {}
	}
}

fn read_state_flags(state: &mut ActionState, root: &Element) {
	let flag = |tag: &str| root.child(tag).is_some_and(|child| is_true(&child.text));
	state.is_sub_state |= flag("isSubState");
	state.is_sometimes_sub_state |= flag("isSometimesSubState");
	state.is_grappler_state |= flag("isGrapplerState");
	state.tags.extend(
		root.children
			.iter()
			.filter(|child| child.tag == "tag")
			.map(|child| child.text.trim().to_owned()),
	);
}

fn tag_texts(root: &Element) -> impl Iterator<Item = String> + '_ {
	root.children
		.iter()
		.filter(|child| child.tag == "tag")
		.map(|child| child.text.trim().to_owned())
		.filter(|text| !text.is_empty())
}
