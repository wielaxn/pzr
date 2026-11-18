//! Soft order edges (spec/mods/pzr-layout.md PM3.2; ledger `mods.pzr.order.001`): `[order] before` and `after`, `vanilla`, `mod:<id>`, a soft cycle, an
//! absent node, and the default slot right after `vanilla`.

mod support;

use pz_modules::{Session, SessionInputs, VanillaState, WorkshopMod};
use support::DataFolder;

fn order_of(session: &Session) -> Vec<String> {
	session.order().iter().map(|n| n.written()).collect()
}

fn inputs(list: &[&str], mods: &[&str]) -> SessionInputs {
	let mut inputs = SessionInputs::default();
	inputs.settings.enabled = list.iter().map(|s| (*s).to_owned()).collect();
	inputs.settings.vanilla_state = VanillaState::Game;
	inputs.workshop_mods = mods
		.iter()
		.map(|id| WorkshopMod {
			id: (*id).to_owned(),
			requires: Vec::new(),
		})
		.collect();
	inputs
}

#[test]
fn with_no_soft_edge_a_module_sits_right_after_vanilla_and_before_the_workshop_mods() {
	let data = DataFolder::new("defaultslot");
	data.shim().module("one", "", &[]).module("two", "", &[]);
	let session = data.session(&inputs(&["one", "two"], &["ModA", "ModB"]));
	assert_eq!(
		order_of(&session),
		["vanilla", "one", "two", "mod:ModA", "mod:ModB"]
	);
}

#[test]
fn without_vanilla_the_modules_are_in_the_players_order() {
	let data = DataFolder::new("novanilla");
	data.module("one", "", &[]).module("two", "", &[]);
	let session = data.session(&inputs(&["two", "one"], &[]));
	assert_eq!(order_of(&session), ["two", "one"]);
}

#[test]
fn after_a_module_moves_a_module_behind_it() {
	let data = DataFolder::new("aftermodule");
	data.module("one", "[order]\nafter = [\"two\"]\n", &[])
		.module("two", "", &[])
		.module("three", "", &[]);
	let session = data.session(&inputs(&["one", "two", "three"], &[]));
	assert_eq!(order_of(&session), ["two", "one", "three"]);
}

#[test]
fn before_a_module_moves_a_module_in_front_of_it() {
	let data = DataFolder::new("beforemodule");
	data.module("one", "", &[]).module("two", "", &[]).module(
		"three",
		"[order]\nbefore = [\"one\"]\n",
		&[],
	);
	let session = data.session(&inputs(&["one", "two", "three"], &[]));
	// The sort always takes the available node that was placed earliest: `two` is available and earlier than `three`, so it goes first.
	assert_eq!(order_of(&session), ["two", "three", "one"]);
}

#[test]
fn before_vanilla_puts_a_module_ahead_of_the_vanilla_game() {
	let data = DataFolder::new("beforevanilla");
	data.shim()
		.module("early", "[order]\nbefore = [\"vanilla\"]\n", &[]);
	let session = data.session(&inputs(&["early"], &["ModA"]));
	assert_eq!(order_of(&session), ["early", "vanilla", "mod:ModA"]);
}

#[test]
fn after_a_workshop_mod_puts_a_module_behind_it() {
	let data = DataFolder::new("aftermod");
	data.shim()
		.module("late", "[order]\nafter = [\"mod:ModB\"]\n", &[])
		.module("plain", "", &[]);
	let session = data.session(&inputs(&["late", "plain"], &["ModA", "ModB", "ModC"]));
	assert_eq!(
		order_of(&session),
		[
			"vanilla", "plain", "mod:ModA", "mod:ModB", "late", "mod:ModC"
		]
	);
}

#[test]
fn before_a_workshop_mod_puts_a_module_in_front_of_it_and_leaves_the_mods_alone() {
	let data = DataFolder::new("beforemod");
	data.shim()
		.module("wrap", "[order]\nbefore = [\"mod:ModB\"]\n", &[]);
	let session = data.session(&inputs(&["wrap"], &["ModA", "ModB"]));
	assert_eq!(
		order_of(&session),
		["vanilla", "wrap", "mod:ModA", "mod:ModB"]
	);
}

#[test]
fn a_soft_cycle_drops_the_edge_of_the_module_placed_later_and_says_so() {
	let data = DataFolder::new("softcycle");
	data.module("first", "[order]\nafter = [\"second\"]\n", &[])
		.module("second", "[order]\nafter = [\"first\"]\n", &[]);
	let session = data.session(&inputs(&["first", "second"], &[]));
	assert_eq!(
		order_of(&session),
		["second", "first"],
		"the earlier module's request holds"
	);
	let line = session
		.lines()
		.iter()
		.find(|l| l.contains("cycle"))
		.expect("a line about the cycle");
	assert!(line.contains("second") && line.contains("first"), "{line}");
}

#[test]
fn an_edge_that_names_a_node_that_is_not_enabled_has_no_effect() {
	let data = DataFolder::new("absent");
	data.shim().module(
		"one",
		"[order]\nafter = [\"ghost\", \"mod:Nobody\"]\nbefore = [\"another_ghost\"]\n",
		&[],
	);
	let session = data.session(&inputs(&["one"], &["ModA"]));
	assert_eq!(order_of(&session), ["vanilla", "one", "mod:ModA"]);
	assert!(session.lines().iter().all(|l| !l.contains("cycle")));
}

#[test]
fn an_optional_dependency_only_orders_and_does_not_enable() {
	let data = DataFolder::new("optional");
	data.module("user", "[dependencies]\noptional = [\"nice\"]\n", &[])
		.module("nice", "", &[]);
	let with = data.session(&inputs(&["user", "nice"], &[]));
	assert_eq!(order_of(&with), ["nice", "user"]);
	let without = data.session(&inputs(&["user"], &[]));
	assert_eq!(order_of(&without), ["user"]);
}
