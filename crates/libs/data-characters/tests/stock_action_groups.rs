//! The typed readers of the action groups and animation sets on the stock install (spec `spec/data/anim-sets.md`, `spec/sim/player-states.md`
//! PS1). Skipped with a message when the install is not there.

use std::path::PathBuf;

use pz_data_characters::animsets::{ActionGroup, AnimSet, XmlTree};

fn media() -> Option<PathBuf> {
	match pz_probe_kit::config::oracle_install() {
		Ok(install) if install.join("media/actiongroups").is_dir() => Some(install.join("media")),
		other => {
			eprintln!("skipped: no install with action groups ({other:?})");
			None
		}
	}
}

fn action_groups(media: &std::path::Path) -> XmlTree {
	XmlTree::read_folder(&media.join("actiongroups")).expect("the action groups are readable")
}

/// `tests/oracle/player/states_table.py` prints 969 lines: the initial state, 98 states and 870 transition lines.
#[test]
fn the_player_group_has_the_states_and_transitions_of_the_table() {
	let Some(media) = media() else { return };
	let group = ActionGroup::read(&action_groups(&media), "player").expect("the player group");
	assert_eq!(group.initial, "idle");
	assert_eq!(group.states().len(), 98);
	let transitions: usize = group
		.states()
		.iter()
		.map(|state| state.transitions.len())
		.sum();
	// The table lists 870 transition lines; three of them lead to their own state (`milkanimal`, `petanimal`, `shearanimal`) and are dropped (G1).
	assert_eq!(transitions, 969 - 1 - 98 - 3);
	assert!(group.unresolved.is_empty(), "{:?}", group.unresolved);
}

#[test]
fn the_locomotion_states_are_sub_states_where_the_data_says() {
	let Some(media) = media() else { return };
	let group = ActionGroup::read(&action_groups(&media), "player").unwrap();
	assert!(group.state("turning").unwrap().is_sub_state);
	assert!(group.state("movement").unwrap().is_sometimes_sub_state);
	assert!(
		group
			.state("idle")
			.unwrap()
			.can_hold(group.state("turning").unwrap())
	);
	assert!(
		!group
			.state("idle")
			.unwrap()
			.can_hold(group.state("idle").unwrap())
	);
	let idle_to_movement = group
		.state("idle")
		.unwrap()
		.transitions
		.iter()
		.find(|t| t.target == "movement")
		.unwrap();
	assert_eq!(idle_to_movement.conditions.len(), 1);
}

#[test]
fn every_action_group_and_animation_set_of_the_install_resolves() {
	let Some(media) = media() else { return };
	let groups = action_groups(&media);
	let sets =
		XmlTree::read_folder(&media.join("AnimSets")).expect("the animation sets are readable");
	let mut nodes = 0;
	for name in [
		"player",
		"zombie",
		"zombie-crawler",
		"player-vehicle",
		"cow",
	] {
		let group = ActionGroup::read(&groups, name).unwrap_or_else(|| panic!("group {name}"));
		assert!(
			group.unresolved.is_empty(),
			"{name}: {:?}",
			group.unresolved
		);
		assert!(
			group.state(&group.initial).is_some(),
			"{name} starts in a state it has"
		);
		let set = AnimSet::read(&sets, name);
		assert!(set.unresolved.is_empty(), "{name}: {:?}", set.unresolved);
		nodes += set.node_count();
	}
	assert!(nodes > 1000, "{nodes} playable nodes");
	// The mannequin set has no action group.
	assert!(AnimSet::read(&sets, "mannequin").unresolved.is_empty());
}
