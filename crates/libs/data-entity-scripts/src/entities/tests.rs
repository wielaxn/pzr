//! Rules of entity scripts on invented scripts (spec entity-components.md; the cases mirror experiment E32):
//! components, merging, templates, the errors that remove an entity and the errors that stop the world.

use super::*;
use pz_data::test_support::read_modules;
use pz_data_items::items::ItemReader;

/// Reads the invented files with the item reader (for the registry numbers) and the entity reader.
fn load(files: &[(&str, &str)]) -> EntityCatalog {
	let mut items = ItemReader::default();
	let mut entities = EntityReader::default();
	read_modules(files, |module, origin| {
		items.read_module(module, origin);
		entities.read_module(module, origin);
	});
	entities.finish(items.finish().registry_len)
}

fn entities(body: &str) -> EntityCatalog {
	load(&[("e.txt", &format!("module Base {{ {body} }}"))])
}

fn present(loaded: &EntityCatalog, name: &str) -> bool {
	loaded.get(name).is_some()
}

fn type_names(loaded: &EntityCatalog, name: &str) -> Vec<&'static str> {
	loaded
		.get(name)
		.unwrap()
		.components
		.components
		.iter()
		.map(EntityComponent::type_name)
		.collect()
}

// Entity blocks (N1 to N5)

#[test]
fn components_keep_the_order_of_their_first_appearance_and_repeats_merge() {
	let loaded = entities(
		"entity A { component UiConfig { xuiSkin = S, } component CraftBench { Recipes = forge, } \
         component UiConfig { entityStyle = ES, uiEnabled = false, } } \
         entity A { component UiConfig { entityStyle = Later, } }",
	);
	assert_eq!(type_names(&loaded, "A"), ["UiConfig", "CraftBench"]);
	let ui = loaded.get("A").unwrap().ui_config().unwrap();
	assert_eq!(ui.skin_name.as_deref(), Some("S"));
	assert_eq!(ui.entity_style.as_deref(), Some("Later"));
	assert!(!ui.ui_enabled);
}

#[test]
fn blocks_that_are_not_component_types_are_ignored_and_the_entity_loads() {
	let loaded = entities(
		"entity A { component Bogus { x = 1, } component uiconfig { } component Undefined { } widget { } \
         component UiConfig { } } entity B { component Script { } } entity C { component MetaTag { } }",
	);
	assert_eq!(type_names(&loaded, "A"), ["UiConfig"]);
	assert!(!present(&loaded, "B") && !present(&loaded, "C"));
}

#[test]
fn a_disabled_entity_is_left_out_and_an_entity_without_components_loads() {
	let loaded = entities(
		"entity A { enabled = false, } entity B { } entity C { debugOnly = true, } entity D { Enabled = TRUE, }",
	);
	assert!(!present(&loaded, "A") && !present(&loaded, "C"));
	assert!(present(&loaded, "B") && present(&loaded, "D"));
	assert!(type_names(&loaded, "B").is_empty());
}

#[test]
fn a_template_creates_its_components_but_copies_nothing() {
	let loaded = entities(
		"template entity T { component UiConfig { xuiSkin = FromTemplate, } component CraftBench { Recipes = forge, } } \
         entity A { entityTemplate = T, } entity B { entityTemplate = T, component UiConfig { uiEnabled = false, } } \
         entity C { entityTemplate = Missing, }",
	);
	let a = loaded.get("A").unwrap();
	assert_eq!(type_names(&loaded, "A"), ["UiConfig", "CraftBench"]);
	assert_eq!(a.ui_config().unwrap().skin_name, None);
	assert!(a.craft_bench().unwrap().recipes.is_none());
	assert!(!loaded.get("B").unwrap().ui_config().unwrap().ui_enabled);
	assert!(!present(&loaded, "C"));
}

#[test]
fn a_template_with_a_sprite_config_removes_the_entity() {
	let loaded = entities(
		"template entity T { component SpriteConfig { face N { layer { row = a, } } } } entity A { entityTemplate = T, }",
	);
	assert!(!present(&loaded, "A"));
}

// UiConfig (C2)

#[test]
fn ui_config_reads_names_as_written_and_ui_enabled_defaults_to_true() {
	let loaded = entities(
		"entity A { component UiConfig { XUISKIN = S, EntityStyle = E, UIENABLED = TRUE, } } \
         entity B { component UiConfig { uiEnabled = yes, } } entity C { component UiConfig { uiEnabled = , xuiSkin =, } }",
	);
	let ui = |name: &str| loaded.get(name).unwrap().ui_config().unwrap().clone();
	assert_eq!(
		(
			ui("A").skin_name.as_deref(),
			ui("A").entity_style.as_deref(),
			ui("A").ui_enabled
		),
		(Some("S"), Some("E"), true)
	);
	assert!(!ui("B").ui_enabled);
	assert_eq!(ui("C"), UiConfig::default());
}

// CraftBench and logic (C4 to C6)

#[test]
fn a_bench_formats_its_tag_query_and_checks_its_channels() {
	let loaded = entities(
		"entity A { component CraftBench { Recipes = Forge ; primitiveforge ; FORGE ; advancedforge, \
         fluidInputChannels = Channel_Red;Channel_Blue, energyInputChannels = Channel_Green, } } \
         entity B { component CraftBench { Recipes = forge, fluidInputChannels = channel_red, } } \
         entity C { component CraftBench { Recipes = forge-primitiveforge, } }",
	);
	let bench = loaded.get("A").unwrap().craft_bench().unwrap();
	assert_eq!(
		bench.recipes.as_ref().unwrap().formatted(),
		"advancedforge;forge;forge;primitiveforge"
	);
	assert_eq!(bench.fluid_input_channels, ["Channel_Red", "Channel_Blue"]);
	assert!(!present(&loaded, "B"));
	assert_eq!(
		loaded
			.get("C")
			.unwrap()
			.craft_bench()
			.unwrap()
			.recipes
			.as_ref()
			.unwrap()
			.formatted(),
		"forge-primitiveforge"
	);
}

#[test]
fn a_start_mode_must_be_spelled_exactly() {
	for (mode, kept) in [
		("Manual", true),
		("Automatic", true),
		("Passive", true),
		("manual", false),
		("Fast", false),
	] {
		let loaded = entities(&format!(
			"entity A {{ component CraftLogic {{ StartMode = {mode}, }} }}"
		));
		assert_eq!(present(&loaded, "A"), kept, "{mode}");
	}
}

// SpriteConfig world checks (N6)

#[test]
fn sprite_errors_name_invalid_unknown_and_shared_sprites() {
	let loaded = entities(
		"entity NoFace { component SpriteConfig { health = 50, } } \
         entity Dup { component SpriteConfig { face N { layer { row = a, } } face S { layer { row = a, } } } } \
         entity One { component SpriteConfig { face N { layer { row = b, } } } } \
         entity Two { component SpriteConfig { face N { layer { row = b c, } } } } \
         entity Ok { component SpriteConfig { face N { layer { row = d, } } } }",
	);
	let known = |name: &str| name != "c";
	let errors = loaded.sprite_errors(&known);
	let subjects: Vec<&str> = errors.iter().map(|e| e.subject.as_str()).collect();
	assert!(subjects.contains(&"Base.NoFace") && subjects.contains(&"Base.Dup"));
	assert!(
		errors
			.iter()
			.any(|e| e.subject == "Base.Two" && e.reason.contains("already used by One"))
	);
	assert!(
		errors
			.iter()
			.any(|e| e.subject == "Base.Two" && e.reason.contains("sprite c does not exist"))
	);
	assert!(!subjects.contains(&"Base.Ok") && !subjects.contains(&"Base.One"));
}

// Other components

#[test]
fn context_menu_entries_read_their_keys_and_a_bad_time_removes_the_entity() {
	let loaded = entities(
		"entity A { component ContextMenuConfig { contextEntry { menu = M, time = 12, allowDistance = true, icon = I, } \
         contextEntry { } widget { } x = 1, } } entity B { component ContextMenuConfig { contextEntry { time = 1.5, } } }",
	);
	let EntityComponent::ContextMenuConfig(menu) = loaded
		.get("A")
		.unwrap()
		.component("ContextMenuConfig")
		.unwrap()
	else {
		panic!("not a menu");
	};
	assert_eq!(menu.entries.len(), 2);
	assert_eq!(
		(
			menu.entries[0].menu.as_deref(),
			menu.entries[0].time,
			menu.entries[0].allow_distance
		),
		(Some("M"), 12, true)
	);
	assert_eq!(
		(menu.entries[1].menu.as_deref(), menu.entries[1].time),
		(None, 5)
	);
	assert!(!present(&loaded, "B"));
}

#[test]
fn wall_coverings_check_their_type_and_sign() {
	let loaded = entities(
		"entity A { component WallCoveringConfig { type = PAINTSIGN, sign = 35, name = N, } } \
         entity B { component WallCoveringConfig { type = glitter, } } entity C { component WallCoveringConfig { sign = 31, } } \
         entity D { component WallCoveringConfig { sign = arrow, } } entity E { component WallCoveringConfig { } }",
	);
	let EntityComponent::WallCoveringConfig(wall) = loaded
		.get("A")
		.unwrap()
		.component("WallCoveringConfig")
		.unwrap()
	else {
		panic!("not a covering");
	};
	assert_eq!(wall.covering_type, Some("paintSign"));
	assert_eq!(
		wall.sign_sprite_name().as_deref(),
		Some("constructedobjects_signs_01_35")
	);
	assert!(!present(&loaded, "B") && !present(&loaded, "C") && !present(&loaded, "D"));
	assert!(present(&loaded, "E"));
}

#[test]
fn a_fluid_container_with_a_bad_number_removes_the_entity_and_lists_its_initial_fluids() {
	let loaded = entities(
		"entity A { component FluidContainer { Capacity = 300, Fluids { fluid = Water:1.0, fluid = Petrol:0.5, } } } \
         entity B { component FluidContainer { Capacity = abc, } }",
	);
	let EntityComponent::FluidContainer(fluid) = loaded
		.get("A")
		.unwrap()
		.component("FluidContainer")
		.unwrap()
	else {
		panic!("not a container");
	};
	assert_eq!(
		fluid.initial_fluids,
		[("Water".to_owned(), 1.0), ("Petrol".to_owned(), 0.5)]
	);
	assert_eq!(
		fluid
			.component
			.as_ref()
			.unwrap()
			.fluid_container_settings()
			.capacity,
		300.0
	);
	assert!(!present(&loaded, "B"));
}

// Names (K17, K19)

// Registry ids (R2)

// Malformed input

#[test]
fn malformed_entity_text_never_panics() {
	for text in [
		"module Base { entity { } }",
		"module Base { entity A { component { } } }",
		"module Base { entity A { component SpriteConfig { face { layer { row } } } } }",
		"module Base { entity A { component Resources { group { } group x { @, = @, } } } }",
		"module Base { template entity { } entity A { entityTemplate = , } }",
		"module Base { entity A { component CraftBench { Recipes = -, fluidInputChannels = ;;, } } }",
		"module Base { entity A { component FluidContainer { Fluids { fluid, fluid =, fluid = x, } } } }",
		"module Base { entity A { component SpriteOverlayConfig { style { progress { face { } } } } } }",
	] {
		let loaded = load(&[("e.txt", text)]);
		let _ = loaded.script_errors();
		let _ = loaded.sprite_errors(&|_| true);
	}
}
