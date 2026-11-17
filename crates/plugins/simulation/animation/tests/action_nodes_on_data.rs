//! The nodes of the player's `actions` animation set on the install's data: which node the variables of the timed actions choose, the clip each plays, the
//! upper-body bones it plays on and the events it fires (spec/sim/action-animations.md AA2, AA-D1 to AA-D4, AA-E1). Skips with a message without the install.

mod support;

use pz_animation::install::load_animation_library;
use pz_animation::logic::node_selection::choose_nodes;
use pz_animation::{AnimationLibrary, AnimationVariables};
use pz_data_characters::animsets::{AnimNode, EventTime};
use support::media;

fn library() -> Option<AnimationLibrary> {
	let media = media()?;
	Some(load_animation_library(&media, &["player"]).expect("the player's set loads"))
}

fn nodes(library: &AnimationLibrary) -> &[AnimNode] {
	&library
		.kind("player")
		.expect("the player")
		.set
		.state("actions")
		.expect("the actions state")
		.nodes
}

/// The nodes the action's variables choose, the first the one that plays the clip: `(name, clip)`.
fn chosen(
	library: &AnimationLibrary,
	variables: &[(&str, &str)],
) -> Vec<(String, String)> {
	let mut set = AnimationVariables::default();
	for (name, value) in variables {
		set.set_text(name, value);
	}
	let all = nodes(library);
	choose_nodes(all, &set)
		.into_iter()
		.map(|at| (all[at].name.clone(), all[at].clip.clone()))
		.collect()
}

fn pick(
	library: &AnimationLibrary,
	variables: &[(&str, &str)],
	node: &str,
	clip: &str,
) {
	let found = chosen(library, variables);
	assert_eq!(
		found.first(),
		Some(&(node.to_owned(), clip.to_owned())),
		"{variables:?} chose {found:?}"
	);
}

#[test]
fn the_actions_variables_choose_the_node_and_clip_the_table_of_the_install_names() {
	let Some(library) = library() else {
		eprintln!("skipped: no install");
		return;
	};
	pick(&library, &[("PerformingAction", "Eat")], "Eat1Hand", "Bob_IdleEating1Hand");
	pick(
		&library,
		&[("PerformingAction", "Eat"), ("FoodType", "2handforced")],
		"Eat2Hands",
		"Bob_IdleEating2Hand",
	);
	pick(
		&library,
		&[("PerformingAction", "Eat"), ("FoodType", "can")],
		"EatFromCan",
		"Bob_IdleEatingFromCan",
	);
	pick(
		&library,
		&[("PerformingAction", "Eat"), ("FoodType", "Pizza")],
		"EatPizza",
		"Bob_IdleEatingPizza",
	);
	pick(&library, &[("PerformingAction", "Drink")], "DrinkBottle", "Bob_DrinkFromBottle");
	pick(
		&library,
		&[("PerformingAction", "Drink"), ("FoodType", "Popcan")],
		"DrinkPopCan",
		"Bob_IdleDrinkPopCan",
	);
	pick(&library, &[("PerformingAction", "TakePills")], "TakePills", "Bob_IdleTakePills");
	pick(
		&library,
		&[("PerformingAction", "TakePills"), ("sneaking", "true")],
		"TakePills_Sneaking",
		"Bob_IdleTakePills_Sneak",
	);
	pick(
		&library,
		&[("PerformingAction", "Read"), ("ReadType", "book")],
		"book",
		"Bob_IdleReadBook",
	);
	pick(
		&library,
		&[("PerformingAction", "Read"), ("ReadType", "newspaper")],
		"newspaper",
		"Bob_IdleReadNewsPaper",
	);
	pick(&library, &[("PerformingAction", "EquipItem")], "EquipItem", "Bob_IdleLooting_Mid");
	pick(&library, &[("PerformingAction", "UnequipItem")], "UnequipItem", "Bob_IdleLooting_Mid");
	pick(
		&library,
		&[("PerformingAction", "WearClothing"), ("WearClothingLocation", "Hat")],
		"WearClothingHat",
		"Bob_BandageHead",
	);
	pick(
		&library,
		&[("PerformingAction", "WearClothing"), ("WearClothingLocation", "Jacket")],
		"WearClothingJacket",
		"Bob_BandageUpperBody",
	);
	pick(
		&library,
		&[("PerformingAction", "WearClothing"), ("WearClothingLocation", "Feet")],
		"WearClothingFeet",
		"Bob_BandageLeftLeg",
	);
	pick(
		&library,
		&[("PerformingAction", "DropWhileMoving")],
		"DropWhileMoving",
		"Bob_IdleLooting_Mid",
	);
	pick(
		&library,
		&[("PerformingAction", "Loot"), ("LootPosition", "Low")],
		"LootLow",
		"Bob_IdleLooting_Low",
	);
	pick(
		&library,
		&[("PerformingAction", "TransferItemOnSelf")],
		"TransferItemOnSelf",
		"Bob_IdleLooting_Mid",
	);
	pick(
		&library,
		&[("PerformingAction", "DetachItem"), ("attachanim", "back")],
		"DetachItem_Back",
		"Bob_Equip_Rifle_Back_Out",
	);
}

fn bones(node: &AnimNode) -> Vec<(String, f32)> {
	node.bone_weights
		.iter()
		.map(|weight| (weight.bone.replace("Bip01_", ""), weight.weight))
		.collect()
}

fn node<'a>(
	library: &'a AnimationLibrary,
	name: &str,
) -> &'a AnimNode {
	nodes(library).iter().find(|node| node.name == name).unwrap_or_else(|| panic!("no node {name}"))
}

#[test]
fn a_node_plays_on_the_bones_its_file_lists_and_a_node_that_lists_none_takes_the_upper_body() {
	let Some(library) = library() else {
		eprintln!("skipped: no install");
		return;
	};
	assert_eq!(bones(node(&library, "TakePills"))[0], ("Spine".to_owned(), 0.2));
	assert!(
		bones(node(&library, "Loot"))
			.iter()
			.any(|(bone, weight)| bone == "Dummy01" && *weight == 1.0),
		"the loot node plays on the whole body"
	);
	assert!(
		bones(node(&library, "EquipItem")).is_empty(),
		"the equip node takes the default list of the upper body (AS18)"
	);
	let whole_body = nodes(&library)
		.iter()
		.filter(|node| node.bone_weights.iter().any(|w| w.bone.ends_with("Dummy01")))
		.count();
	let default_mask = nodes(&library).iter().filter(|node| node.bone_weights.is_empty()).count();
	assert!(
		whole_body > 100 && default_mask > 90,
		"whole body {whole_body}, default mask {default_mask}"
	);
}

#[test]
fn the_events_the_nodes_fire_are_the_ones_the_audio_pass_list_names() {
	let Some(library) = library() else {
		eprintln!("skipped: no install");
		return;
	};
	let events = |name: &str| {
		node(&library, name)
			.events
			.iter()
			.map(|e| (e.name.clone(), e.time, e.parameter.clone()))
			.collect::<Vec<_>>()
	};
	assert_eq!(
		events("TakePills"),
		[("PlaySound".to_owned(), EventTime::Fraction(0.07), "FirstAidTakePills".to_owned())]
	);
	assert_eq!(events("book"), [("PageFlip".to_owned(), EventTime::Fraction(0.6), String::new())]);
	assert_eq!(
		events("AttachItem_Back"),
		[("attachConnect".to_owned(), EventTime::Fraction(0.5), String::new())]
	);
	assert_eq!(
		events("DetachItem_BeltLeft"),
		[("detachConnect".to_owned(), EventTime::Fraction(0.5), String::new())]
	);
	for quiet in [
		"Eat1Hand",
		"Eat2Hands",
		"DrinkBottle",
		"EquipItem",
		"UnequipItem",
		"WearClothingHat",
		"WearClothingJacket",
		"DropWhileMoving",
		"TransferItemOnSelf",
	] {
		assert!(events(quiet).is_empty(), "{quiet} fires no event");
	}
	let with_events = nodes(&library).iter().filter(|node| !node.events.is_empty()).count();
	assert_eq!(with_events, 79, "the install's actions set has 79 nodes with events");
}
