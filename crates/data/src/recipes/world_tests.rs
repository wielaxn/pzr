//! World-start refusal (spec craft-recipes.md V2, V4, V6, V7) on invented script files: no dump can check it, so
//! these tests are its harness.

use crate::test_support::load;
use crate::{WorldLoadError, world_or_refusal};

const ITEMS: &str =
    "module Base { item A { Tags = Thermal, } item B { } timedAction Saw { } fluid Water { } }";

/// The refusal reasons for one invented recipe file, or none when the world starts.
fn refusal(recipes: &str) -> Vec<String> {
    match world_or_refusal(load(&[("a.txt", ITEMS), ("b.txt", recipes)])) {
        Ok(_) => Vec::new(),
        Err(WorldLoadError::Refused(errors)) => errors.iter().map(ToString::to_string).collect(),
        Err(other) => panic!("{other}"),
    }
}

fn refused_naming(recipes: &str, recipe: &str, words: &str) {
    let errors = refusal(recipes);
    assert!(
        errors
            .iter()
            .any(|e| e.starts_with(recipe) && e.contains(words)),
        "expected a refusal for {recipe} mentioning '{words}', got {errors:?}"
    );
}

#[test]
fn a_clean_world_starts_and_reading_errors_only_remove_the_recipe() {
    assert!(refusal("module Base { craftRecipe Ok { timedAction = Saw, inputs { item 1 [B], } outputs { item 1 Base.A, } } \
                     craftRecipe Bad { time = abc, outputs { item 1 Base.Nowhere, } } }")
        .is_empty());
}

#[test]
fn a_missing_output_item_refuses_the_world() {
    refused_naming(
        "module Base { craftRecipe R1 { outputs { item 1 Base.Nowhere, } } }",
        "Base.R1",
        "Base.Nowhere",
    );
}

#[test]
fn a_missing_mapper_result_or_pattern_refuses_the_world() {
    refused_naming(
        "module Base { craftRecipe R2 { inputs { item 1 [B] mappers[m], } outputs { item 1 mapper:m, } \
         itemMapper m { Base.A = Base.Gone, } } }",
        "Base.R2",
        "Base.Gone",
    );
}

#[test]
fn an_input_tag_no_item_carries_or_an_unregistered_tag_refuses_the_world() {
    refused_naming(
        "module Base { craftRecipe R3 { inputs { item 1 tags[base:hammer], } } }",
        "Base.R3",
        "base:hammer",
    );
    refused_naming(
        "module Base { craftRecipe R4 { inputs { item 1 tags[base:zz-no-tag], } } }",
        "Base.R4",
        "registered",
    );
}

#[test]
fn unknown_fluids_and_categories_refuse_the_world() {
    refused_naming(
        "module Base { craftRecipe R5 { inputs { item 1 [*], -fluid 1 [Petrolz], } } }",
        "Base.R5",
        "Petrolz",
    );
    refused_naming(
        "module Base { craftRecipe R6 { inputs { fluid 1 categories[Nope], } } }",
        "Base.R6",
        "Nope",
    );
}

#[test]
fn an_attached_line_needs_an_item_parent_of_amount_one() {
    refused_naming(
        "module Base { craftRecipe R7 { inputs { item 2 [B], -fluid 1 [Water], } } }",
        "Base.R7",
        "amount 1",
    );
}

#[test]
fn two_inputs_with_prop1_refuse_the_world() {
    refused_naming(
        "module Base { craftRecipe R8 { inputs { item 1 [A] flags[Prop1], item 1 [B] flags[Prop1], } } }",
        "Base.R8",
        "Prop1",
    );
}

#[test]
fn an_unknown_timed_action_refuses_the_world() {
    refused_naming(
        "module Base { craftRecipe R9 { timedAction = NoSuchAction, } }",
        "Base.R9",
        "NoSuchAction",
    );
}

#[test]
fn every_error_is_reported_not_only_the_first() {
    let errors = refusal(
        "module Base { craftRecipe X1 { outputs { item 1 Base.Gone1, } } craftRecipe X2 { timedAction = Gone2, } }",
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
}

#[test]
fn a_container_filter_naming_no_fluid_refuses_the_world() {
    let errors = match world_or_refusal(load(&[(
        "a.txt",
        "module Base { fluid Water { } item Jar { component FluidContainer { whitelist { fluids { Water, Nectar, } } } } }",
    )])) {
        Err(WorldLoadError::Refused(errors)) => errors,
        _ => Vec::new(),
    };
    assert!(
        errors
            .iter()
            .any(|e| e.subject == "Base.Jar" && e.reason.contains("Nectar")),
        "{errors:?}"
    );
}
