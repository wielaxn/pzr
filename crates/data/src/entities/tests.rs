//! Rules of entity scripts on invented scripts (spec entity-components.md; the cases mirror experiment E32):
//! components, merging, templates, the errors that remove an entity and the errors that stop the world.

use super::*;
use crate::LoadedScripts;
use crate::test_support::load;

fn entities(body: &str) -> LoadedScripts {
    load(&[("e.txt", &format!("module Base {{ {body} }}"))])
}

fn present(loaded: &LoadedScripts, name: &str) -> bool {
    loaded.entities.get(name).is_some()
}

fn type_names(loaded: &LoadedScripts, name: &str) -> Vec<&'static str> {
    loaded
        .entities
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
    let ui = loaded.entities.get("A").unwrap().ui_config().unwrap();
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
    let a = loaded.entities.get("A").unwrap();
    assert_eq!(type_names(&loaded, "A"), ["UiConfig", "CraftBench"]);
    assert_eq!(a.ui_config().unwrap().skin_name, None);
    assert!(a.craft_bench().unwrap().recipes.is_none());
    assert!(
        !loaded
            .entities
            .get("B")
            .unwrap()
            .ui_config()
            .unwrap()
            .ui_enabled
    );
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
    let ui = |name: &str| {
        loaded
            .entities
            .get(name)
            .unwrap()
            .ui_config()
            .unwrap()
            .clone()
    };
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
    let bench = loaded.entities.get("A").unwrap().craft_bench().unwrap();
    assert_eq!(
        bench.recipes.as_ref().unwrap().formatted(),
        "advancedforge;forge;forge;primitiveforge"
    );
    assert_eq!(bench.fluid_input_channels, ["Channel_Red", "Channel_Blue"]);
    assert!(!present(&loaded, "B"));
    assert_eq!(
        loaded
            .entities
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
fn a_bench_offers_the_recipes_whose_tags_match_its_query() {
    let loaded = load(&[(
        "r.txt",
        "module Base { craftRecipe Hammered { time = 1, tags = Forge, inputs { } } \
         craftRecipe Cooked { time = 1, tags = Oven;Forge, inputs { } } \
         craftRecipe Other { time = 1, tags = Other, inputs { } } \
         entity A { component CraftBench { Recipes = forge-oven, } } entity B { component CraftBench { Recipes = nothing, } } }",
    )]);
    let names = |entity: &str| -> Vec<String> {
        loaded
            .entities
            .get(entity)
            .unwrap()
            .bench_recipes(&loaded.recipes.craft_recipes)
            .iter()
            .map(|r| r.identity.name.clone())
            .collect()
    };
    assert_eq!(names("A"), ["Hammered"]);
    assert!(names("B").is_empty());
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
    let errors = loaded.entities.sprite_errors(&known);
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
        .entities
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
        .entities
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
fn a_fluid_container_with_a_bad_number_removes_the_entity_and_lists_its_initial_fluids() {
    let loaded = entities(
        "entity A { component FluidContainer { Capacity = 300, Fluids { fluid = Water:1.0, fluid = Petrol:0.5, } } } \
         entity B { component FluidContainer { Capacity = abc, } }",
    );
    let EntityComponent::FluidContainer(fluid) = loaded
        .entities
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

#[test]
fn an_entity_recipe_takes_its_name_from_its_skin_style() {
    use crate::tables::TranslationTable;
    use crate::xui_skins::SkinTexts;
    let loaded = load(&[(
        "n.txt",
        "module Base { xuiConfig P { String { styleBar, } } \
         xuiSkin default { entity { DisplayName = Generic Entity, } entity ES_A { DisplayName = Fine Bench, } } \
         xuiSkin Other { entity ES_A { DisplayName = Other Bench, } } \
         entity WithUi { component UiConfig { entityStyle = ES_A, } } \
         entity OtherSkin { component UiConfig { xuiSkin = Other, entityStyle = ES_A, } } \
         entity UnknownStyle { component UiConfig { entityStyle = ES_Missing, } } \
         entity UnknownSkin { component UiConfig { xuiSkin = Nope, entityStyle = ES_A, } } \
         entity NoUi { } }",
    )]);
    let recipes = TranslationTable::from_json(
        r#"{"NoUi":"No Ui Translated","FineBench":"Fine Bench (translated)"}"#,
    );
    let entity_texts = TranslationTable::default();
    let texts = SkinTexts {
        recipe_names: &recipes,
        entity_texts: &entity_texts,
    };
    let name = |entity: &str| entity_recipe_name(&loaded.entities, &loaded.skins, &texts, entity);
    assert_eq!(name("WithUi"), "Fine Bench (translated)");
    assert_eq!(name("OtherSkin"), "Other Bench");
    assert_eq!(name("UnknownStyle"), "Generic Entity");
    assert_eq!(name("UnknownSkin"), "Fine Bench (translated)");
    assert_eq!(name("NoUi"), "No Ui Translated");
    assert_eq!(name("Nobody"), "Nobody");
    assert_eq!(
        display_name_debug(&loaded.entities, &loaded.skins, &texts, "NoUi"),
        NO_UI_DISPLAY_NAME
    );
}

// Registry ids (R2)

#[test]
fn entities_are_numbered_after_the_items_by_bucket_then_first_met() {
    let loaded = entities(
        "item Axe { } item Saw { } entity A { } entity B { } entity C { enabled = false, }",
    );
    let ids: Vec<u32> = ["A", "B"]
        .iter()
        .map(|n| loaded.entities.get(n).unwrap().registry_id)
        .collect();
    assert!(ids.iter().all(|id| (2..5).contains(id)), "{ids:?}");
    assert_ne!(ids[0], ids[1]);
    assert_eq!(loaded.items.registry_len, 2);
}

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
        let _ = loaded.entities.script_errors();
        let _ = loaded.entities.sprite_errors(&|_| true);
    }
}
