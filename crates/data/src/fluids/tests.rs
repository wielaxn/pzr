//! Fluid and energy rules on invented scripts (spec fluids.md; cases mirror experiment E18).

use crate::hashing::in_hash_order;
use crate::test_support::load;

use super::{FLUID_CATEGORIES, Rgb};

#[test]
fn repeated_definitions_merge_categories_and_replace_keys() {
    let l = load(&[(
        "f.txt",
        "module Base { fluid ZzA { DisplayName = One, Categories { Water, Beverage, } Properties { Calories = 12.5, } } \
         fluid ZzA { DisplayName = Two, Categories { Fuel, } Properties { lipids = 3, } } }",
    )]);
    let fluid = l.fluids.fluid("ZzA").unwrap();
    let names: Vec<&str> = fluid
        .categories
        .iter()
        .map(|&i| FLUID_CATEGORIES[i])
        .collect();
    assert_eq!(names, ["Beverage", "Fuel", "Water"]);
    assert_eq!(fluid.display_name_key.as_deref(), Some("Two"));
    assert_eq!((fluid.properties[5], fluid.properties[7]), (12.5, 3.0));
    assert_eq!(fluid.identity.loaded_body_count(), 4);
}

#[test]
fn unknown_category_or_bad_number_removes_the_fluid() {
    let l = load(&[(
        "f.txt",
        "module Base { fluid Bad1 { Categories { ZzNope, } } fluid Bad2 { Properties { Calories = abc, } } \
         fluid Good { Properties { ZzUnknown = 1, } } }",
    )]);
    assert!(l.fluids.fluid("Bad1").is_none() && l.fluids.fluid("Bad2").is_none());
    assert!(l.fluids.fluid("Good").is_some());
    assert_eq!(l.fluids.problems.len(), 2);
}

#[test]
fn colour_keys_build_over_the_default_and_names_win() {
    let l = load(&[(
        "f.txt",
        "module Base { fluid A { color = 0.1:0.2:0.3, } fluid B { r = 0.5, g = 0.25, } fluid C { } \
         fluid D { color = 1:2, } fluid E { ColorReference = Gold, color = 0.1:0.1:0.1, } }",
    )]);
    let colour = |n: &str| l.fluids.fluid(n).unwrap().shown_colour();
    assert_eq!(colour("A"), Rgb([0.1, 0.2, 0.3]));
    assert_eq!(colour("B"), Rgb([0.5, 0.25, 1.0]));
    assert_eq!(colour("C"), Rgb([0.0, 0.0, 1.0]));
    assert_eq!(colour("D"), Rgb([0.0, 0.0, 1.0]));
    assert_ne!(colour("E"), Rgb([0.1, 0.1, 0.1]));
}

#[test]
fn built_in_types_match_ignoring_case_and_fluids_are_in_name_hash_order() {
    let l = load(&[(
        "f.txt",
        "module Base { fluid water { } fluid ZzOwn { } fluid Beer { } }",
    )]);
    let names: Vec<&str> = l
        .fluids
        .fluids
        .iter()
        .map(|f| f.identity.name.as_str())
        .collect();
    let first_met = ["water", "ZzOwn", "Beer"];
    let expected: Vec<&str> = in_hash_order(&first_met)
        .into_iter()
        .map(|i| first_met[i])
        .collect();
    assert_eq!(names, expected);
    assert_eq!(
        l.fluids.fluid("water").unwrap().built_in_type(),
        Some("Water")
    );
    assert_eq!(l.fluids.fluid("ZzOwn").unwrap().built_in_type(), None);
}

#[test]
fn poison_and_blend_lists() {
    let l = load(&[(
        "f.txt",
        "module Base { fluid P { Poison { maxEffect = Mild, minAmount = 2, } \
         BlendWhiteList { whitelist = true, fluid = Water/Beer, fluids { Beer, ZzX, } categories { Fuel/Water, } } } \
         fluid Q { Poison { maxEffect = mild, } } }",
    )]);
    let p = l.fluids.fluid("P").unwrap();
    assert_eq!((p.poison_effect, p.poison_min_amount), (1, 2.0));
    let filter = p.blend_whitelist.as_ref().unwrap();
    assert_eq!(filter.fluids, ["Water", "Beer", "ZzX"]);
    assert_eq!(filter.categories.len(), 2);
    assert!(l.fluids.fluid("Q").is_none());
}

#[test]
fn energies_start_white_and_read_their_colour_keys() {
    let l = load(&[(
        "f.txt",
        "module Base { energy ZzEnergy { DisplayName = ZzName, Color = 0.5:0.25:1.0, } energy N { } \
         energy Two { Color = 0.5:0.25, } energy R { r = 0.25, } }",
    )]);
    let colour = |n: &str| l.fluids.energy(n).unwrap().colour;
    assert_eq!(colour("ZzEnergy"), Rgb([0.5, 0.25, 1.0]));
    assert_eq!(colour("N"), Rgb([1.0, 1.0, 1.0]));
    assert_eq!(colour("Two"), Rgb([1.0, 1.0, 1.0]));
    assert_eq!(colour("R"), Rgb([0.25, 1.0, 1.0]));
    assert_eq!(l.fluids.energy("ZzEnergy").unwrap().built_in_type(), None);
}
