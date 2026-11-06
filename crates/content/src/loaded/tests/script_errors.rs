//! The errors that stop the world, raised by entity, skin and timed action scripts (spec entity-components.md
//! N6, xui-skins.md K11, craft-recipes.md V7).

use super::load;
use crate::LoadedScripts;
use pz_data_entity_scripts::entities::{EntityComponent, StartMode};
use pz_data_entity_scripts::xui_skins::testing::CONFIG;

fn entities(body: &str) -> LoadedScripts {
	load(&[("e.txt", &format!("module Base {{ {body} }}"))])
}

fn present(loaded: &LoadedScripts, name: &str) -> bool {
	loaded.entities.get(name).is_some()
}

fn skins(body: &str) -> LoadedScripts {
	load(&[("s.txt", &format!("module Base {{ {CONFIG} {body} }}"))])
}

#[test]
fn a_bench_without_recipes_stops_the_world_and_a_logic_component_may_have_none() {
	let loaded = entities(
		"entity A { component CraftBench { } } entity B { component CraftBench { Recipes = , } }",
	);
	assert_eq!(loaded.world_start_errors.len(), 2);
	assert!(
		loaded.world_start_errors[0]
			.reason
			.contains("Recipe tag query")
	);
	let loaded = entities(
		"entity A { component CraftLogic { } component DryingCraftLogic { StartMode = Passive, } }",
	);
	assert!(loaded.world_start_errors.is_empty());
	let EntityComponent::Logic(logic) = loaded
		.entities
		.get("A")
		.unwrap()
		.component("CraftLogic")
		.unwrap()
	else {
		panic!("not a logic component");
	};
	assert_eq!(
		(logic.start_mode, logic.recipes.is_none()),
		(StartMode::Manual, true)
	);
}

#[test]
fn resource_lines_are_checked_when_the_world_starts() {
	let loaded =
		entities("entity A { component Resources { group craft_inputs { Item@Input@20, } } }");
	assert!(loaded.world_start_errors.is_empty());
	let loaded =
		entities("entity A { component Resources { group craft_inputs { Item@Sideways@20, } } }");
	assert_eq!(loaded.world_start_errors.len(), 1);
	assert!(present(&loaded, "A"));
}

#[test]
fn faults_while_reading_remove_only_that_skin() {
	for bad in [
		"xuiSkin Bad { colors { C_A = 1 : x, } }",
		"xuiSkin Bad { entity { components { NotAType = P, } } }",
		"xuiSkin Bad { entity { components { CraftBench { ListOrderZ = abc, } } } }",
		"xuiSkin Bad { entity default { } }",
		"xuiSkin Bad { entity DEFAULT { } }",
		"xuiSkin Bad { ISButton a.b { } }",
		"xuiSkin Bad { ISButton DEFAULT { } }",
		"xuiSkin Bad { colors { C_A = 1, } } xuiSkin Bad { entity { components { Nope { } } } }",
	] {
		let loaded = skins(&format!("xuiSkin Good {{ }} {bad}"));
		assert!(loaded.skins.script("Bad").is_none(), "{bad}");
		assert!(loaded.skins.skin("Good").is_some(), "{bad}");
		assert!(loaded.world_start_errors.is_empty(), "{bad}");
	}
}

#[test]
fn an_unknown_import_or_unregistered_variable_stops_the_world() {
	let loaded = skins("xuiSkin A { imports { Nowhere, } }");
	assert!(
		loaded
			.skins
			.build_error
			.as_deref()
			.unwrap()
			.contains("Nowhere")
	);
	assert!(
		loaded
			.world_start_errors
			.iter()
			.any(|e| e.subject == "xuiSkin")
	);
	let loaded = skins("xuiSkin A { ISButton { notRegistered = 1, } }");
	assert!(
		loaded
			.skins
			.build_error
			.as_deref()
			.unwrap()
			.contains("notRegistered")
	);
	assert!(loaded.skins.skins.is_empty());
}

#[test]
fn disabled_actions_are_not_listed_and_recipes_naming_them_refuse_the_world() {
	let loaded = load(&[
		(
			"a.txt",
			"module Base { timedAction Off { Enabled = false, } timedAction On { } }",
		),
		(
			"b.txt",
			"module Base { craftRecipe NeedsOff { timedAction = Off, inputs { item 1 [Base.X], } } }",
		),
	]);
	let listed: Vec<&str> = loaded
		.timed_actions
		.actions
		.iter()
		.map(|a| a.identity.name.as_str())
		.collect();
	assert_eq!(listed, ["On"]);
	assert!(
		loaded
			.world_start_errors
			.iter()
			.any(|e| e.subject == "Base.NeedsOff")
	);
}
