//! Rules of the kinds without stock blocks on the invented scripts of experiment E33 (spec unused-kinds.md), plus
//! malformed input.

use super::*;
use crate::items::ItemScript;
use crate::script::{ScriptFile, clean_script_text, modules_of_file};
use crate::test_support::{file, load};

const ORIGIN: DefinitionOrigin<'static> = DefinitionOrigin {
    source_id: "pz-vanilla",
    file_name: "media/scripts/t.txt",
};

fn read(body: &str) -> UnusedKindCatalog {
    let script_file: ScriptFile = file("pz-vanilla", "t.txt");
    let text = format!("module Base {{ {body} }}");
    let cleaned = clean_script_text(&text);
    let mut readers = UnusedKindReaders::default();
    for module in modules_of_file(&cleaned, &script_file).unwrap() {
        readers.read_module(&module, ORIGIN);
    }
    readers.finish()
}

// stringList

#[test]
fn string_list_values_are_trimmed_unique_and_keep_entries_with_equals() {
    let catalog = read("stringList L { alpha, beta, beta,  gamma delta ,\n key = value,\n last }");
    // The last entry has no comma and is lost.
    assert_eq!(
        catalog.string_list("L").unwrap().values,
        ["alpha", "beta", "gamma delta", "key = value"]
    );
}

#[test]
fn string_list_repeat_replaces_and_disabled_is_left_out() {
    let catalog = read(
        "stringList R { one, two, } stringList R { three, one, } stringList D { enabled = false, x, } \
         stringList E { }",
    );
    assert_eq!(catalog.string_list("R").unwrap().values, ["three", "one"]);
    assert!(catalog.string_list("D").is_none());
    assert!(catalog.string_list("E").unwrap().values.is_empty());
}

// itemFilter

fn items() -> crate::LoadedScripts {
    load(&[(
        "items.txt",
        "module Base { \
         item Axe { Type = Weapon, Tags = Hammer, } item Hammer { Type = Weapon, Tags = Hammer, } \
         item Apple { ItemType = base:food, } item Log { Type = Normal, } item Plank { Type = Normal, } }",
    )])
}

fn allowed(
    catalog: &UnusedKindCatalog,
    filter: &str,
    loaded: &crate::LoadedScripts,
) -> Vec<String> {
    let filter = catalog.item_filter(filter).unwrap();
    let all: Vec<&ItemScript> = loaded.items.catalog.all().iter().collect();
    let mut names: Vec<String> = all
        .into_iter()
        .filter(|item| filter.allows_item(item))
        .map(|item| item.name().to_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn item_filters_allow_by_item_type_name_and_tag() {
    let loaded = items();
    let catalog = read(
        "itemFilter A { items = Base.Axe/Base.Hammer, } \
         itemFilter B { items { Base.Axe, Base.Log/Base.Plank, } } \
         itemFilter C { items = Base.Axe/Base.Hammer/Base.Log, blacklist { items = Base.Hammer, } } \
         itemFilter D { blacklist { items = Base.Axe, } } \
         itemFilter E { } \
         itemFilter F { tags = hammer, } \
         itemFilter G { types = Food, } \
         itemFilter H { ITEMS = Base.Axe, Items = Base.Hammer, } \
         itemFilter I { items =  Base.Axe  /  Base.Log , }",
    );
    assert_eq!(allowed(&catalog, "A", &loaded), ["Axe", "Hammer"]);
    assert_eq!(allowed(&catalog, "B", &loaded), ["Axe", "Log", "Plank"]);
    assert_eq!(allowed(&catalog, "C", &loaded), ["Axe", "Log"]);
    assert_eq!(
        allowed(&catalog, "D", &loaded),
        ["Apple", "Hammer", "Log", "Plank"]
    );
    assert_eq!(allowed(&catalog, "E", &loaded).len(), 5);
    assert_eq!(allowed(&catalog, "F", &loaded), ["Axe", "Hammer"]);
    assert_eq!(allowed(&catalog, "G", &loaded), ["Apple"]);
    assert_eq!(allowed(&catalog, "H", &loaded), ["Axe", "Hammer"]);
    assert_eq!(allowed(&catalog, "I", &loaded), ["Axe", "Log"]);
}

#[test]
fn item_filter_ignores_empty_keys_and_entries_with_equals_in_child_blocks() {
    let catalog = read("itemFilter A { = Base.Axe, items =, items { x = y, Base.Log, } }");
    let filter = catalog.item_filter("A").unwrap();
    assert_eq!(filter.white_list.items, ["Base.Log"]);
}

// fluidFilter

#[test]
fn fluid_filter_kinds_follow_the_last_kind_key() {
    let catalog = read(
        "fluidFilter W { fluid = Water, } \
         fluidFilter K { fluid = Water, filterType = blacklist, } \
         fluidFilter KB { fluid = Water, blacklist = true, } \
         fluidFilter WB { fluid = Water, whitelist = false, } \
         fluidFilter M { fluid = Water/Bleach, category = Beverage, } \
         fluidFilter B { fluids { Water, Bleach, } categories { Beverage, } } \
         fluidFilter C { category = Beverage, } \
         fluidFilter L { blacklist = true, whitelist = true, }",
    );
    let white = |name: &str| catalog.fluid_filter(name).unwrap().settings.is_white_list;
    assert_eq!(
        ["W", "K", "KB", "WB", "M", "B", "C", "L"].map(white),
        [true, false, false, false, true, true, true, true]
    );
    let single = |name: &str| {
        catalog
            .fluid_filter(name)
            .unwrap()
            .settings
            .is_single_fluid()
    };
    assert_eq!(
        ["W", "M", "B", "C"].map(single),
        [true, false, false, false]
    );
    assert_eq!(
        catalog.fluid_filter("B").unwrap().settings,
        catalog.fluid_filter("M").unwrap().settings
    );
}

#[test]
fn fluid_filter_with_an_unknown_name_refuses_the_world() {
    let catalog = read("fluidFilter U { fluid = NoSuchFluid, category = NoSuchCategory, }");
    let errors = catalog.world_start_errors(&crate::fluids::FluidCatalog::default());
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].subject, "Base.U");
}

// uniquerecipe

#[test]
fn unique_recipe_reads_key_value_pieces_and_keeps_the_last_piece() {
    let catalog = read(
        "uniquerecipe U { BaseRecipeItem:Base.Pot, Item:Base.Rice, Item:Base.Egg, Hunger:5, Hapiness:3, Boredom:-1 }",
    );
    let recipe = catalog.unique_recipe("U").unwrap();
    assert_eq!(recipe.base_item.as_deref(), Some("Base.Pot"));
    assert_eq!(recipe.items, ["Base.Rice", "Base.Egg"]);
    assert_eq!(
        (
            recipe.hunger_bonus,
            recipe.happiness_bonus,
            recipe.boredom_bonus
        ),
        (5, 3, -1)
    );
}

#[test]
fn unique_recipe_with_a_bad_number_is_removed_and_other_pieces_are_ignored() {
    let catalog = read(
        "uniquerecipe Bad { Hunger:abc, } uniquerecipe Ok { hunger:1, junk, Item:, :x, Hunger: 2 : 9, }",
    );
    assert!(catalog.unique_recipe("Bad").is_none());
    let ok = catalog.unique_recipe("Ok").unwrap();
    assert_eq!(ok.hunger_bonus, 2);
    assert_eq!(ok.items, [""]);
}

// legacy recipe

#[test]
fn legacy_recipe_reads_only_the_ingredient_lines() {
    let catalog = read(
        "recipe Old { Base.Plank=2, keep Base.Hammer, destroy Base.Nails;3, Result:Base.Chair, Time:50.0, \
         Category:Carpentry, SkillRequired:Woodwork=2, }",
    );
    let recipe = catalog.legacy_recipe("Old").unwrap();
    let sources: Vec<_> = recipe
        .sources
        .iter()
        .map(|s| (s.items.clone(), s.count, s.use_amount, s.keep, s.destroy))
        .collect();
    assert_eq!(
        sources,
        vec![
            (vec!["Base.Plank".to_owned()], 2.0, 0.0, false, false),
            (vec!["Base.Hammer".to_owned()], 1.0, 0.0, true, false),
            (vec!["Base.Nails".to_owned()], 1.0, 3.0, false, true),
        ]
    );
    assert_eq!(recipe.needed_item_count(), 4.0);
}

#[test]
fn legacy_recipe_item_lists_null_and_empty_lines() {
    let catalog = read("recipe Old { A/B/C, null, =3, Base.Nails=x, }");
    // `A/B/C` is one source with three items, `null` one with none; the empty ones add nothing; a bad number
    // removes the recipe.
    assert!(catalog.legacy_recipe("Old").is_none());
    let catalog = read("recipe Old { A/B/C, null, =3, }");
    let recipe = catalog.legacy_recipe("Old").unwrap();
    assert_eq!(recipe.sources.len(), 2);
    assert_eq!(recipe.sources[0].items, ["A", "B", "C"]);
    assert!(recipe.sources[1].items.is_empty());
}

#[test]
fn legacy_recipe_repeat_appends_sources() {
    let catalog = read("recipe R { Base.A, } recipe R { Base.B, }");
    assert_eq!(catalog.legacy_recipe("R").unwrap().sources.len(), 2);
}
