//! The node each traversal state's variables select, over every node of the 14 traversal state folders of the install: the table is the
//! one `tests/oracle/traversal/dump_nodes.py --json` prints (animation-state AS11, player-traversal TV30 to TV38). For each node a variable
//! set that satisfies its conditions is made and the nodes our selection picks are compared with the nodes an independent evaluation of the
//! table picks. The test skips when the install or Python is missing.

mod support;

use std::collections::BTreeMap;
use std::process::Command;

use pz_animation::install::load_animation_library;
use pz_animation::logic::node_selection::choose_nodes;
use pz_animation::logic::player_variables::player_defaults;
use pz_animation::{AnimationLibrary, AnimationVariables};
use pz_core::local_config::repo_root;
use serde_json::Value;
use support::media;

/// One node of the table: its state, name, number of conditions and the groups of conditions (a group passes when all its tests pass; the
/// node when any group does).
struct Row {
	state: String,
	name: String,
	groups: Vec<Vec<(String, String, String)>>,
	condition_count: usize,
}

fn rows_of(table: &Value) -> Vec<Row> {
	table
		.as_array()
		.expect("a list of nodes")
		.iter()
		.map(|row| {
			let mut groups = vec![Vec::new()];
			let mut condition_count = 0;
			for condition in row["conditions"].as_array().expect("conditions") {
				let part = |at: usize| condition[at].as_str().expect("text").to_owned();
				condition_count += 1;
				if part(1) == "OR" {
					groups.push(Vec::new());
				} else if let Some(group) = groups.last_mut() {
					group.push((part(0).to_ascii_lowercase(), part(1), part(2)));
				}
			}
			Row {
				state: row["state"].as_str().expect("state").to_ascii_lowercase(),
				name: row["name"].as_str().expect("name").to_owned(),
				groups,
				condition_count,
			}
		})
		.collect()
}

/// A variable set under which `group` passes, or `None` when two of its tests contradict.
fn satisfy(group: &[(String, String, String)]) -> Option<AnimationVariables> {
	let mut wanted: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
	for (variable, kind, value) in group {
		let test = (kind.as_str(), value.as_str());
		if wanted.insert(variable.as_str(), test).is_some_and(|earlier| earlier != test) {
			return None;
		}
	}
	let mut variables = player_defaults();
	for (variable, (kind, value)) in wanted {
		match kind {
			"BOOL" => variables.set_flag(variable, value == "true"),
			"STRING" => variables.set_text(variable, value),
			"STRNEQ" => variables.set_text(variable, &format!("not-{value}")),
			other => panic!("a condition type this test does not know: {other}"),
		}
	}
	Some(variables)
}

/// Whether the group passes under `variables`, written out here so the test does not lean on the selection it checks.
fn group_passes(
	group: &[(String, String, String)],
	variables: &AnimationVariables,
) -> bool {
	group.iter().all(|(variable, kind, value)| match kind.as_str() {
		"BOOL" => variables.flag(variable) == (value == "true"),
		"STRING" => variables.text(variable).eq_ignore_ascii_case(value),
		"STRNEQ" => !variables.text(variable).eq_ignore_ascii_case(value),
		other => panic!("a condition type this test does not know: {other}"),
	})
}

/// The nodes that play: of those that pass, the ones with the most conditions (no node of these folders sets a condition priority).
fn expected_nodes(
	rows: &[&Row],
	variables: &AnimationVariables,
) -> Vec<String> {
	let passing: Vec<&&Row> = rows
		.iter()
		.filter(|row| row.groups.iter().any(|group| group_passes(group, variables)))
		.collect();
	let best = passing.iter().map(|row| row.condition_count).max();
	let mut names: Vec<String> = passing
		.iter()
		.filter(|row| Some(row.condition_count) == best)
		.map(|row| row.name.clone())
		.collect();
	names.sort();
	names
}

fn chosen_nodes(
	library: &AnimationLibrary,
	state: &str,
	variables: &AnimationVariables,
) -> Vec<String> {
	let nodes =
		&library.kind("player").expect("the player kind").set.state(state).expect("a state").nodes;
	let mut names: Vec<String> =
		choose_nodes(nodes, variables).into_iter().map(|index| nodes[index].name.clone()).collect();
	names.sort();
	names
}

fn node_table() -> Option<Value> {
	let path = std::env::temp_dir().join(format!("pz-traversal-nodes-{}.json", std::process::id()));
	let script = repo_root().join("tests/oracle/traversal/dump_nodes.py");
	let done = Command::new("python3")
		.arg(&script)
		.arg("--json")
		.arg(&path)
		.current_dir(repo_root())
		.output()
		.ok()?;
	if !done.status.success() {
		eprintln!("skipped: the node dump failed: {}", String::from_utf8_lossy(&done.stderr));
		return None;
	}
	let table = serde_json::from_str(&std::fs::read_to_string(&path).ok()?).ok();
	let _ = std::fs::remove_file(&path);
	table
}

#[test]
fn every_traversal_node_is_chosen_as_the_table_says() {
	let Some(media) = media() else {
		return;
	};
	let Some(table) = node_table() else {
		return;
	};
	let library = load_animation_library(&media, &["player"]).expect("the animation data reads");
	let rows = rows_of(&table);
	let (mut compared, mut own_node_plays, mut differences) = (0, 0, Vec::new());
	for row in &rows {
		let in_state: Vec<&Row> = rows.iter().filter(|other| other.state == row.state).collect();
		for group in &row.groups {
			let Some(variables) = satisfy(group) else {
				continue;
			};
			compared += 1;
			let (ours, expected) = (
				chosen_nodes(&library, &row.state, &variables),
				expected_nodes(&in_state, &variables),
			);
			own_node_plays += usize::from(ours.contains(&row.name));
			if ours != expected {
				differences
					.push(format!("{}/{}: ours {ours:?}, table {expected:?}", row.state, row.name));
			}
		}
	}
	println!(
		"{} nodes, {compared} variable sets, the node itself plays under {own_node_plays}",
		rows.len()
	);
	assert!(compared >= rows.len(), "every node has a variable set");
	assert!(differences.is_empty(), "{} differences: {differences:#?}", differences.len());
}

#[test]
fn the_library_holds_every_node_of_the_table_and_no_other_in_these_states() {
	let Some(media) = media() else {
		return;
	};
	let Some(table) = node_table() else {
		return;
	};
	let library = load_animation_library(&media, &["player"]).expect("the animation data reads");
	let rows = rows_of(&table);
	let states: std::collections::BTreeSet<&str> =
		rows.iter().map(|row| row.state.as_str()).collect();
	assert_eq!(states.len(), 14, "the 14 traversal state folders");
	for state in states {
		let mut table_names: Vec<&str> =
			rows.iter().filter(|row| row.state == state).map(|row| row.name.as_str()).collect();
		let mut library_names: Vec<String> = library
			.kind("player")
			.expect("the player kind")
			.set
			.state(state)
			.expect("the state")
			.nodes
			.iter()
			.map(|node| node.name.clone())
			.collect();
		table_names.sort_unstable();
		library_names.sort();
		assert_eq!(library_names, table_names, "{state}");
	}
}
