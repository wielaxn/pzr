//! Fixing rules on invented scripts (spec fixing.md; cases mirror experiment E25).

use crate::LoadedScripts;
use crate::fixings::Fixing;
use crate::test_support::load;

fn fixing<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l Fixing> {
    loaded
        .fixings
        .fixings
        .iter()
        .find(|f| f.identity.name == name)
}

fn names(loaded: &LoadedScripts) -> Vec<&str> {
    loaded
        .fixings
        .fixings
        .iter()
        .map(|f| f.identity.name.as_str())
        .collect()
}

fn fix_names(loaded: &LoadedScripts, item: &str) -> Vec<String> {
    loaded
        .fixings
        .fixes_for(item)
        .unwrap()
        .iter()
        .map(|f| f.identity.name.clone())
        .collect()
}

#[test]
fn a_full_block_sets_every_value() {
    let loaded = load(&[(
        "a.txt",
        "module Base { fixing Zz Fix Full { Require = Base.Axe; Base.HandAxe, Fixer = Base.Hammer, \
         Fixer = Base.Nails=3; Woodwork=2;Mechanics = 4, GlobalItem = Base.Glue=2, ConditionModifier = 1.25, } }",
    )]);
    let f = fixing(&loaded, "Zz Fix Full").unwrap();
    assert_eq!(
        f.required_items,
        Some(vec!["Base.Axe".to_owned(), "Base.HandAxe".to_owned()])
    );
    assert_eq!(f.fixers.len(), 2);
    assert_eq!(
        (
            f.fixers[0].item.as_str(),
            f.fixers[0].uses,
            f.fixers[0].skills.is_none()
        ),
        ("Base.Hammer", 1, true)
    );
    assert_eq!(
        (f.fixers[1].item.as_str(), f.fixers[1].uses),
        ("Base.Nails", 3)
    );
    let skills = f.fixers[1].skills.as_ref().unwrap();
    assert_eq!(
        (skills[1].skill_name.as_str(), skills[1].level),
        ("Mechanics", 4)
    );
    assert_eq!(
        f.global_item.as_ref().map(|g| (g.item.as_str(), g.uses)),
        Some(("Base.Glue", 2))
    );
    assert_eq!(f.condition_modifier, 1.25);
}

#[test]
fn defaults_keys_and_the_last_entry_without_a_comma() {
    let loaded = load(&[(
        "a.txt",
        "module Base { fixing Zz Empty { } fixing Zz Lower { require = Base.Axe, fixer = Base.Hammer, \
         conditionmodifier = 3, } fixing Zz NoComma { Require = Base.Axe, Fixer = Base.Hammer } }",
    )]);
    let empty = fixing(&loaded, "Zz Empty").unwrap();
    assert_eq!(
        (
            empty.required_items.is_none(),
            empty.fixers.len(),
            empty.condition_modifier
        ),
        (true, 0, 1.0)
    );
    let lower = fixing(&loaded, "Zz Lower").unwrap();
    assert!(
        lower.required_items.is_none()
            && lower.fixers.is_empty()
            && lower.condition_modifier == 1.0
    );
    let no_comma = fixing(&loaded, "Zz NoComma").unwrap();
    assert_eq!(
        (no_comma.required_items.is_some(), no_comma.fixers.len()),
        (true, 1)
    );
}

#[test]
fn enabled_and_debug_only_are_not_read() {
    let loaded = load(&[(
        "a.txt",
        "module Base { fixing Zz Off { Enabled = false, DebugOnly = true, } }",
    )]);
    assert_eq!(names(&loaded), ["Zz Off"]);
}

#[test]
fn bad_fixers_global_items_and_modifiers_remove_the_fixing() {
    let loaded = load(&[(
        "a.txt",
        "module Base { fixing Zz A { Fixer = Base.Nails = 3, } fixing Zz B { Fixer = Base.Nails=x, } \
         fixing Zz C { Fixer = Base.Nails; Woodwork, } fixing Zz D { Fixer = Base.Nails; Woodwork=high, } \
         fixing Zz E { GlobalItem = Base.Glue=y, } fixing Zz F { ConditionModifier = lots, } fixing Zz Ok { Fixer = Base.Nails=-2, } }",
    )]);
    assert_eq!(names(&loaded), ["Zz Ok"]);
    assert_eq!(loaded.fixings.problems.len(), 6);
}

#[test]
fn repeated_require_and_fixer_entries_append_and_global_items_replace() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { fixing Zz Merge { Require = Base.Axe, Fixer = Base.Hammer, GlobalItem = Base.Tape, ConditionModifier = 2, } }",
        ),
        (
            "b.txt",
            "module Base { fixing Zz Merge { Require = Base.HandAxe; Base.Crowbar, Fixer = Base.Nails=5, GlobalItem = Base.Glue=3, ConditionModifier = 0.75, } }",
        ),
    ]);
    let f = fixing(&loaded, "Zz Merge").unwrap();
    assert_eq!(f.required_items.as_ref().unwrap().len(), 3);
    assert_eq!(f.fixers.len(), 2);
    assert_eq!(f.global_item.as_ref().unwrap().item, "Base.Glue");
    assert_eq!(f.condition_modifier, 0.75);
}

#[test]
fn fixings_are_found_by_required_item_in_list_order() {
    let loaded = load(&[(
        "a.txt",
        "module Base { fixing Zz One { Require = Base.Axe, } fixing Zz Two { Require = Base.Axe; Base.Axe; Base.Saw, } \
         fixing Zz Three { Require = Base.Saw, } }",
    )]);
    let mut axe = fix_names(&loaded, "Base.Axe");
    axe.sort();
    assert_eq!(axe, ["Zz One", "Zz Two"]);
    assert_eq!(fix_names(&loaded, "Base.Saw").len(), 2);
    assert!(fix_names(&loaded, "base.axe").is_empty());
}

#[test]
fn one_fixing_without_a_required_list_breaks_the_lookup_for_every_item() {
    let loaded = load(&[(
        "a.txt",
        "module Base { fixing Zz Good { Require = Base.Axe, } fixing Zz Bare { } }",
    )]);
    assert!(loaded.fixings.fixes_for("Base.Axe").is_err());
    assert!(loaded.fixings.fixes_for("Base.Other").is_err());
}

#[test]
fn garbage_scripts_do_not_panic() {
    for text in [
        "module Base { fixing",
        "module Base { fixing X { Fixer = ;;;; , Require = ;, GlobalItem = =, } }",
        "module Base { fixing { Fixer = } }",
        "module Base { fixing X { Fixer = a; = =, } }",
    ] {
        let loaded = load(&[("a.txt", text)]);
        let _ = loaded.fixings.fixes_for("x");
    }
}
