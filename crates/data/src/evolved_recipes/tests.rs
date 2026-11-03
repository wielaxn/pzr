//! Evolved recipe rules on invented scripts (spec evolved-recipes.md; cases mirror experiment E24).

use crate::LoadedScripts;
use crate::evolved_recipes::EvolvedRecipe;
use crate::tables::TranslationTable;
use crate::test_support::load;

fn recipe<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l EvolvedRecipe> {
    loaded
        .evolved_recipes
        .recipes
        .iter()
        .find(|r| r.identity.name == name)
}

fn names(loaded: &LoadedScripts) -> Vec<&str> {
    loaded
        .evolved_recipes
        .recipes
        .iter()
        .map(|r| r.identity.name.as_str())
        .collect()
}

fn joined(loaded: &LoadedScripts, name: &str) -> Vec<String> {
    recipe(loaded, name)
        .unwrap()
        .items
        .iter()
        .map(|i| format!("{}|{}|{}", i.full_type(), i.use_amount, u8::from(i.cooked)))
        .collect()
}

#[test]
fn a_full_block_sets_every_value() {
    let loaded = load(&[(
        "a.txt",
        "module Base { evolvedrecipe Zz Full { BaseItem = Base.Pot, ResultItem = Mod.Soup, Name = Zz Soup, \
         MaxItems = 7, MinimumWater = 0.9, Cookable = false, AddIngredientIfCooked = TRUE, IsHidden = true, \
         AllowFrozenItem = yes, AddIngredientSound = Slurp, Template = ZzTpl, } }",
    )]);
    let r = recipe(&loaded, "Zz Full").unwrap();
    assert_eq!(r.base_item.as_deref(), Some("Base.Pot"));
    assert_eq!(r.result_item.as_deref(), Some("Mod.Soup"));
    assert_eq!(r.result_item_name(), Some("Soup"));
    assert_eq!((r.max_items, r.minimum_water), (7, 0.9));
    assert!(r.cookable && r.add_ingredient_if_cooked && r.hidden);
    assert!(!r.allow_frozen);
    assert_eq!(r.add_ingredient_sound.as_deref(), Some("Slurp"));
    assert_eq!(r.template_name(), "ZzTpl");
}

#[test]
fn a_block_that_sets_nothing_has_the_defaults() {
    let loaded = load(&[("a.txt", "module Base { evolvedrecipe ZzEmpty { } }")]);
    let r = recipe(&loaded, "ZzEmpty").unwrap();
    assert_eq!((r.base_item.as_ref(), r.result_item.as_ref()), (None, None));
    assert_eq!((r.max_items, r.minimum_water, r.cookable), (0, 0.0, false));
    assert_eq!(r.template_name(), "ZzEmpty");
    assert_eq!(r.result_item_name(), None);
}

#[test]
fn keys_are_case_sensitive_and_the_last_entry_needs_no_comma() {
    let loaded = load(&[(
        "a.txt",
        "module Base { evolvedrecipe Lower { baseitem = Base.Pot, maxitems = 4 } \
         evolvedrecipe NoComma { BaseItem = Base.Pan, ResultItem = Base.Fry } }",
    )]);
    let lower = recipe(&loaded, "Lower").unwrap();
    assert_eq!((lower.base_item.as_ref(), lower.max_items), (None, 0));
    let no_comma = recipe(&loaded, "NoComma").unwrap();
    assert_eq!(no_comma.result_item.as_deref(), Some("Base.Fry"));
}

#[test]
fn the_kind_word_is_removed_from_the_name_wherever_it_occurs() {
    let loaded = load(&[(
        "a.txt",
        "module Base { evolvedrecipe Zzevolvedrecipez { } }",
    )]);
    assert_eq!(names(&loaded), ["Zzz"]);
}

#[test]
fn a_bad_max_or_water_removes_the_recipe_and_loading_continues() {
    let loaded = load(&[(
        "a.txt",
        "module Base { evolvedrecipe BadMax { MaxItems = 1.5, } evolvedrecipe BadWater { MinimumWater = x, } \
         evolvedrecipe BlankMax { MaxItems = , } evolvedrecipe Fine { MaxItems = 2, } }",
    )]);
    assert_eq!(names(&loaded), ["Fine"]);
    assert_eq!(loaded.evolved_recipes.problems.len(), 3);
}

#[test]
fn disabled_and_debug_only_recipes_are_not_listed() {
    let loaded = load(&[(
        "a.txt",
        "module Base { evolvedrecipe Off { enabled = FALSE, } evolvedrecipe Dbg { DebugOnly = true, } \
         evolvedrecipe On { Enabled = true, } }",
    )]);
    assert_eq!(names(&loaded), ["On"]);
}

#[test]
fn definitions_merge_key_by_key_and_cookable_stays_on() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { evolvedrecipe M { BaseItem = Base.Pot, MaxItems = 2, Cookable = true, Name = First, } \
             evolvedrecipe M { MaxItems = 5, ResultItem = Base.Soup, Cookable = false, } }",
        ),
        (
            "b.txt",
            "module Base { evolvedrecipe M { Name = Last, MaxItems = 1, MaxItems = 6, } }",
        ),
    ]);
    let r = recipe(&loaded, "M").unwrap();
    assert_eq!(r.base_item.as_deref(), Some("Base.Pot"));
    assert_eq!(r.result_item.as_deref(), Some("Base.Soup"));
    assert_eq!((r.max_items, r.cookable), (6, true));
    assert_eq!(r.original_name(), "Last");
    assert_eq!(r.identity.loaded_body_count(), 6);
}

#[test]
fn a_later_bad_definition_removes_the_recipe_whole() {
    let loaded = load(&[(
        "a.txt",
        "module Base { evolvedrecipe M { MaxItems = 2, } evolvedrecipe M { MaxItems = no, } }",
    )]);
    assert!(recipe(&loaded, "M").is_none());
}

#[test]
fn the_display_name_is_looked_up_whole_in_the_english_names() {
    let loaded = load(&[(
        "a.txt",
        "module Base { evolvedrecipe AddTimer { } evolvedrecipe Other { Name = Add Timer, } }",
    )]);
    let table = TranslationTable::from_json(r#"{"AddTimer": "Add Timer to Bomb"}"#);
    assert_eq!(
        recipe(&loaded, "AddTimer").unwrap().display_name(&table),
        "Add Timer to Bomb"
    );
    assert_eq!(
        recipe(&loaded, "Other").unwrap().display_name(&table),
        "Add Timer"
    );
    assert_eq!(recipe(&loaded, "Other").unwrap().block_name(), "Other");
}

const RECIPES: &str = "module Base { \
    evolvedrecipe Soup { BaseItem = Base.Pot, ResultItem = Base.PotOfSoup, Template = Broth, } \
    evolvedrecipe Stew { BaseItem = Base.Pot, ResultItem = Base.PotOfStew, Template = broth, } \
    evolvedrecipe Salad { BaseItem = Base.Bowl, ResultItem = Base.Salad, Cookable = true, AddIngredientIfCooked = true, } \
    evolvedrecipe Rice { BaseItem = Base.Pot, ResultItem = Base.PotOfRice, } \
    evolvedrecipe Stir fry { BaseItem = Base.Pan, ResultItem = Base.StirFry, } }";

#[test]
fn items_reach_recipes_by_name_and_by_template_ignoring_case() {
    let loaded = load(&[
        ("a_recipes.txt", RECIPES),
        (
            "b_items.txt",
            "module Base { item Carrot { EvolvedRecipe = Broth:4, } item Leek { EvolvedRecipe = Salad:2|Cooked;Soup:7, } }",
        ),
    ]);
    assert_eq!(
        joined(&loaded, "Soup"),
        ["Base.Carrot|4|0", "Base.Leek|7|0"]
    );
    assert_eq!(joined(&loaded, "Stew"), ["Base.Carrot|4|0"]);
    assert_eq!(joined(&loaded, "Salad"), ["Base.Leek|2|1"]);
    assert!(joined(&loaded, "Rice").is_empty());
}

#[test]
fn old_key_names_reach_the_renamed_recipes() {
    let loaded = load(&[
        ("a_recipes.txt", RECIPES),
        (
            "b_items.txt",
            "module Base { item Grain { EvolvedRecipe = RicePot:2;Roasted Vegetables:4, } }",
        ),
    ]);
    assert_eq!(joined(&loaded, "Rice"), ["Base.Grain|2|0"]);
    assert_eq!(joined(&loaded, "Stir fry"), ["Base.Grain|4|0"]);
}

#[test]
fn a_repeated_key_of_one_item_keeps_the_later_entry() {
    let loaded = load(&[
        ("a_recipes.txt", RECIPES),
        (
            "b_items.txt",
            "module Base { item Pea { EvolvedRecipe = Salad:5|Cooked;Salad:6, } }",
        ),
    ]);
    assert_eq!(joined(&loaded, "Salad"), ["Base.Pea|6|0"]);
}

#[test]
fn a_later_definition_of_an_item_adds_its_entries() {
    let loaded = load(&[
        ("a_recipes.txt", RECIPES),
        (
            "b_items.txt",
            "module Base { item Pea { EvolvedRecipe = Salad:5, } item Pea { EvolvedRecipe = Soup:2, } }",
        ),
    ]);
    assert_eq!(joined(&loaded, "Salad"), ["Base.Pea|5|0"]);
    assert_eq!(joined(&loaded, "Soup"), ["Base.Pea|2|0"]);
}

#[test]
fn items_of_the_same_name_in_two_modules_replace_each_other() {
    let loaded = load(&[
        ("a_recipes.txt", RECIPES),
        (
            "b_items.txt",
            "module Base { item Pea { EvolvedRecipe = Salad:5, } } module Mod { item Pea { EvolvedRecipe = Salad:9, } }",
        ),
    ]);
    assert_eq!(joined(&loaded, "Salad"), ["Mod.Pea|9|0"]);
}

#[test]
fn a_recipe_of_another_module_is_named_with_its_module() {
    let loaded = load(&[
        (
            "a_recipes.txt",
            "module Mod { evolvedrecipe ModDish { BaseItem = Mod.Plate, } }",
        ),
        (
            "b_items.txt",
            "module Base { item Pea { EvolvedRecipe = Mod.ModDish:3, } }",
        ),
    ]);
    assert_eq!(joined(&loaded, "ModDish"), ["Base.Pea|3|0"]);
    assert!(loaded.world_start_errors.is_empty());
}

#[test]
fn items_with_a_bad_amount_are_removed_and_take_no_part() {
    let loaded = load(&[
        ("a_recipes.txt", RECIPES),
        (
            "b_items.txt",
            "module Base { item Bad1 { EvolvedRecipe = Salad:x, } item Bad2 { EvolvedRecipe = Salad:, } \
             item Bad3 { EvolvedRecipe = Salad:Cooked|5, } item Good { EvolvedRecipe = Salad:1, } }",
        ),
    ]);
    assert_eq!(joined(&loaded, "Salad"), ["Base.Good|1|0"]);
    assert!(loaded.items.catalog.get("Base.Bad1").is_none());
}

#[test]
fn an_entry_that_reaches_no_recipe_refuses_the_world() {
    let loaded = load(&[
        ("a_recipes.txt", RECIPES),
        (
            "b_items.txt",
            "module Base { item Pea { EvolvedRecipe = NoSuchRecipe:1, } }",
        ),
    ]);
    assert_eq!(loaded.world_start_errors.len(), 1);
    assert_eq!(loaded.world_start_errors[0].subject, "Base.Pea");
}

#[test]
fn a_disabled_recipe_cannot_be_named() {
    let loaded = load(&[
        (
            "a_recipes.txt",
            "module Base { evolvedrecipe Gone { Enabled = false, } }",
        ),
        (
            "b_items.txt",
            "module Base { item Pea { EvolvedRecipe = Gone:1, } }",
        ),
    ]);
    assert_eq!(loaded.world_start_errors.len(), 1);
}

#[test]
fn the_items_of_a_recipe_are_listed_in_hash_order_of_their_names() {
    // "a" and "q" share bucket 1 of 16 and "b" is bucket 2; ties keep the order put, which is q before a.
    let loaded = load(&[
        ("a_recipes.txt", "module Base { evolvedrecipe R { } }"),
        (
            "b_items.txt",
            "module Base { item b { EvolvedRecipe = R:1, } item q { EvolvedRecipe = R:2, } item a { EvolvedRecipe = R:3, } }",
        ),
    ]);
    let order: Vec<_> = recipe(&loaded, "R")
        .unwrap()
        .items
        .iter()
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(order, ["q", "a", "b"]);
}

#[test]
fn the_lookup_offers_recipes_whose_base_or_result_is_the_item() {
    let loaded = load(&[("a_recipes.txt", RECIPES)]);
    let catalog = &loaded.evolved_recipes;
    let offered = |item: &str, cooked: bool| -> Vec<String> {
        catalog
            .offered_for(item, cooked)
            .iter()
            .map(|r| r.identity.name.clone())
            .collect()
    };
    assert_eq!(offered("Base.Pot", false).len(), 3);
    assert_eq!(offered("Base.PotOfSoup", false), ["Soup"]);
    assert!(offered("Base.Pot", true).is_empty());
    assert_eq!(offered("Base.Bowl", true), ["Salad"]);
    assert!(offered("Base.Unknown", false).is_empty());
    assert!(catalog.get("Stir fry").is_some() && catalog.get("Nope").is_none());
}

#[test]
fn garbage_scripts_do_not_panic() {
    for text in [
        "module Base { evolvedrecipe",
        "module Base { evolvedrecipe X { = , = = , }",
        "module Base { evolvedrecipe { BaseItem = } }",
        "evolvedrecipe X { }",
        "module Base { evolvedrecipe X { a { b { } } c = d } }",
    ] {
        let _ = load(&[("a.txt", text)]);
    }
}
