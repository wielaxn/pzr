//! The node the melee state chooses for each weapon type and kind of swing (task WPN-7; spec weapon-melee WM2, WM3): for the variables a press sets
//! (`Weapon`, `AttackType`, `CriticalHit`, `AimFloorAnim`, `AttackFromBehind`) the machine's node choice gives the node the data lists for them, and
//! the nodes the spec's table names play the clip it gives, with its hit moment and the melee delay at its end.

mod support;

use pz_animation::AnimationVariables;
use pz_animation::install::load_animation_library;
use pz_animation::logic::node_selection::choose_nodes;
use pz_data_characters::animsets::{AnimNode, EventTime, NodeConditionKind};
use support::media;

/// The variables that satisfy every condition of a node (equality on a text or a flag; the flags a condition does not name are false).
fn variables_for(node: &AnimNode) -> AnimationVariables {
	let mut variables = AnimationVariables::default();
	for name in ["CriticalHit", "AimFloorAnim", "AttackFromBehind", "KnifeCritStarted"] {
		variables.set_flag(name, false);
	}
	for condition in &node.conditions {
		match condition.kind {
			NodeConditionKind::Text => variables.set_text(&condition.variable, &condition.value),
			NodeConditionKind::Flag => variables
				.set_flag(&condition.variable, condition.value.eq_ignore_ascii_case("true")),
			_ => {}
		}
	}
	variables
}

fn melee_nodes(library: &pz_animation::AnimationLibrary) -> Vec<AnimNode> {
	let kind = library.kind("player").expect("the player kind");
	kind.set.state("melee").expect("the melee state").nodes.clone()
}

// ledger: weapon.melee.nodes.001
#[test]
fn every_node_of_the_melee_state_is_chosen_by_the_variables_of_its_own_conditions() {
	let Some(media) = media() else {
		return;
	};
	let library = load_animation_library(&media, &["player"]).expect("the player's animation set");
	let nodes = melee_nodes(&library);
	assert!(
		nodes.len() > 35,
		"the melee state has the swing nodes of every weapon type: {}",
		nodes.len()
	);
	let mut wrong = Vec::new();
	for node in &nodes {
		let chosen = choose_nodes(&nodes, &variables_for(node));
		let names: Vec<&str> = chosen.iter().map(|index| nodes[*index].name.as_str()).collect();
		if names.first() != Some(&node.name.as_str()) {
			wrong.push(format!("{} is not chosen by its own conditions: {names:?}", node.name));
		}
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The rows of the table of WM2 that the stock's probes confirmed: (weapon type, attack type, critical, on the floor, clip, hit moment, melee delay).
const ANCHORS: [(&str, &str, bool, bool, &str, f32, f32); 12] = [
	("1handed", "", false, false, "Bob_Attack1Hand01_Hit", 0.25, 12.0),
	("1handed", "overhead", false, false, "Bob_Attack1Hand02_Hit", 0.25, 12.0),
	("1handed", "miss", false, false, "Bob_Attack1Hand01_Miss", 0.25, 12.0),
	("2handed", "", false, false, "Bob_AttackBat01_Hit", 0.25, 12.0),
	("2handed", "uppercut", true, false, "Bob_AttackBat03_CritHit", 0.25, 12.0),
	("2handed", "", false, true, "Bob_AttackFloorBat", 0.35, 12.0),
	("knife", "", false, false, "Bob_AttackKnife01_Hit", 0.25, 8.0),
	("knife", "", true, false, "Bob_AttackKnife01_CritHit", 0.35, 0.0),
	("knife", "", false, true, "Bob_AttackFloorStab", 0.4, 8.0),
	("heavy", "", false, false, "Bob_Attack2H_Heavy01_Hit", 0.25, 12.0),
	("heavy", "overhead", false, false, "Bob_Attack2H_Heavy02_Hit", 0.32, 12.0),
	("spear", "default", false, false, "Bob_AttackSpear02_Hit", 0.25, 8.0),
];

// ledger: weapon.melee.nodes.001
#[test]
fn the_nodes_of_the_spec_table_play_its_clip_with_its_hit_moment_and_delay() {
	let Some(media) = media() else {
		return;
	};
	let library = load_animation_library(&media, &["player"]).expect("the player's animation set");
	let nodes = melee_nodes(&library);
	let mut wrong = Vec::new();
	for (weapon, kind, critical, floor, clip, moment, delay) in ANCHORS {
		let mut variables = AnimationVariables::default();
		variables.set_text("Weapon", weapon);
		if !kind.is_empty() {
			variables.set_text("AttackType", kind);
		}
		variables.set_flag("CriticalHit", critical);
		variables.set_flag("AimFloorAnim", floor);
		variables.set_flag("AttackFromBehind", false);
		let Some(index) = choose_nodes(&nodes, &variables).first().copied() else {
			wrong.push(format!("{weapon} {kind}: no node"));
			continue;
		};
		let node = &nodes[index];
		let hit = node
			.events
			.iter()
			.find(|event| event.name == "AttackCollisionCheck")
			.map(|event| event.time);
		let melee_delay = node
			.events
			.iter()
			.find(|event| event.name == "SetMeleeDelay")
			.and_then(|event| event.parameter.parse::<f32>().ok())
			.unwrap_or(0.0);
		let hit_ok = matches!(hit, Some(EventTime::Fraction(at)) if (at - moment).abs() < 1e-4);
		if node.clip != clip || !hit_ok || (melee_delay - delay).abs() > 1e-4 {
			wrong.push(format!(
				"{weapon} {kind} crit {critical} floor {floor}: node {} clip {} hit {hit:?} delay {melee_delay}; the table says {clip} {moment} {delay}",
				node.name, node.clip
			));
		}
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
