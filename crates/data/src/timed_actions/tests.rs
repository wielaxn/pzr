//! Timed action rules on invented scripts (spec timed-actions.md; cases mirror experiment E26).

use crate::LoadedScripts;
use crate::test_support::load;
use crate::timed_actions::{SoundTime, TimedAction};

fn action<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l TimedAction> {
    loaded
        .timed_actions
        .actions
        .iter()
        .find(|a| a.identity.name == name)
}

fn names(loaded: &LoadedScripts) -> Vec<&str> {
    loaded
        .timed_actions
        .actions
        .iter()
        .map(|a| a.identity.name.as_str())
        .collect()
}

#[test]
fn a_full_block_sets_every_value() {
    let loaded = load(&[(
        "a.txt",
        "module Base { timedAction Full { metabolics = HeavyWork, time = 33, faceObject = TRUE, cantSit = yes, \
         prop1 = Base.Hammer, prop2 = Base.Nails, actionAnim = Hit, animVarKey = Weapon, animVarVal = Hammer, \
         sound = Bang, soundTime = animation_event, completionSound = Done, muscleStrainFactor = 0.5, \
         muscleStrainParts = Hand_L;ForeArm_R, } }",
    )]);
    let a = action(&loaded, "Full").unwrap();
    assert_eq!((a.metabolics.as_str(), a.time), ("HeavyWork", 33));
    assert!(a.face_object && !a.cant_sit);
    assert_eq!(
        (a.prop1.as_deref(), a.prop2.as_deref()),
        (Some("Base.Hammer"), Some("Base.Nails"))
    );
    assert_eq!(
        (
            a.action_anim.as_deref(),
            a.anim_var_key.as_deref(),
            a.anim_var_val.as_deref()
        ),
        (Some("Hit"), Some("Weapon"), Some("Hammer"))
    );
    assert_eq!(
        (a.sound.as_deref(), a.completion_sound.as_deref()),
        (Some("Bang"), Some("Done"))
    );
    assert_eq!(a.sound_time, SoundTime::AnimationEvent);
    assert!(a.has_muscle_strain());
    assert_eq!(a.full_type(), "Base.Full");
}

#[test]
fn a_block_that_sets_nothing_has_the_defaults() {
    let loaded = load(&[("a.txt", "module Base { timedAction Empty { } }")]);
    let a = action(&loaded, "Empty").unwrap();
    assert_eq!(
        (a.metabolics.as_str(), a.time, a.sound_time),
        ("Default", -1, SoundTime::ActionStart)
    );
    assert!(!a.face_object && !a.cant_sit && !a.has_muscle_strain());
    assert!(a.prop1.is_none() && a.sound.is_none() && a.action_anim.is_none());
}

#[test]
fn keys_compare_ignoring_case_but_values_keep_theirs() {
    let loaded = load(&[(
        "a.txt",
        "module Base { timedAction Upper { METABOLICS = LightWork, Time = 7, FACEOBJECT = true, ActionAnim = KeepCase, } }",
    )]);
    let a = action(&loaded, "Upper").unwrap();
    assert_eq!(
        (a.metabolics.as_str(), a.time, a.face_object),
        ("LightWork", 7, true)
    );
    assert_eq!(a.action_anim.as_deref(), Some("KeepCase"));
}

#[test]
fn entries_split_at_the_first_equals_and_blank_or_loose_entries_are_ignored() {
    let loaded = load(&[(
        "a.txt",
        "module Base { timedAction Odd { prop1 = a=b, prop2 = , strayword, unknown = 1, time = 20 } }",
    )]);
    let a = action(&loaded, "Odd").unwrap();
    assert_eq!(a.prop1.as_deref(), Some("a=b"));
    assert!(a.prop2.is_none());
    assert_eq!(a.time, -1, "the last entry without a comma is lost");
}

#[test]
fn the_last_of_a_repeated_key_wins() {
    let loaded = load(&[(
        "a.txt",
        "module Base { timedAction Rep { time = 1, time = 2, } }",
    )]);
    assert_eq!(action(&loaded, "Rep").unwrap().time, 2);
}

#[test]
fn bad_values_remove_the_action_and_loading_continues() {
    let loaded = load(&[(
        "a.txt",
        "module Base { timedAction BadMeta { metabolics = heavywork, } timedAction BadTime { time = 1.5, } \
         timedAction BadWord { time = abc, } timedAction BadWhen { soundTime = ACTION_START, } \
         timedAction BadFloat { muscleStrainFactor = lots, } timedAction Max { metabolics = MAX, time = -5, } }",
    )]);
    assert_eq!(names(&loaded), ["Max"]);
    assert_eq!(action(&loaded, "Max").unwrap().time, -5);
    assert_eq!(loaded.timed_actions.problems.len(), 5);
}

#[test]
fn muscle_strain_needs_a_part_and_a_factor_above_zero() {
    let loaded = load(&[(
        "a.txt",
        "module Base { timedAction NoFactor { muscleStrainParts = Hand_L, } \
         timedAction Zero { muscleStrainFactor = 0, muscleStrainParts = Hand_L, } \
         timedAction Negative { muscleStrainFactor = -1, muscleStrainParts = Hand_L, } \
         timedAction NoParts { muscleStrainFactor = 1, } \
         timedAction Unknown { muscleStrainFactor = 1, muscleStrainParts = ZzNotAPart, } \
         timedAction Spaced { muscleStrainFactor = 1, muscleStrainParts = hand_l ; HAND_R, } \
         timedAction Replaced { muscleStrainFactor = 1, muscleStrainParts = Hand_L, muscleStrainParts = , } }",
    )]);
    let strain = |name: &str| action(&loaded, name).unwrap().has_muscle_strain();
    assert!(!strain("NoFactor") && !strain("Zero") && !strain("Negative") && !strain("NoParts"));
    assert!(strain("Unknown") && strain("Spaced") && strain("Replaced"));
}

#[test]
fn definitions_merge_and_a_later_definition_sets_only_the_keys_it_has() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { timedAction Merge { metabolics = LightWork, prop1 = Base.A, } timedAction Merge { time = 20, prop2 = Base.B, faceObject = false, } }",
        ),
        (
            "b.txt",
            "module Base { timedAction Merge { sound = Late, } }",
        ),
    ]);
    let a = action(&loaded, "Merge").unwrap();
    assert_eq!((a.metabolics.as_str(), a.time), ("LightWork", 20));
    assert_eq!(
        (a.prop1.as_deref(), a.prop2.as_deref(), a.sound.as_deref()),
        (Some("Base.A"), Some("Base.B"), Some("Late"))
    );
    assert_eq!(a.identity.loaded_body_count(), 6);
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
    assert_eq!(names(&loaded), ["On"]);
    assert!(
        loaded
            .world_start_errors
            .iter()
            .any(|e| e.subject == "Base.NeedsOff")
    );
}

#[test]
fn the_kind_word_is_removed_only_in_its_exact_case() {
    let loaded = load(&[(
        "a.txt",
        "module Base { timedAction ZztimedActionz { } timedAction Zztimedactionz { } }",
    )]);
    assert_eq!(names(&loaded).len(), 2);
    assert!(action(&loaded, "Zzz").is_some() && action(&loaded, "Zztimedactionz").is_some());
}

#[test]
fn garbage_scripts_do_not_panic() {
    for text in [
        "module Base { timedAction",
        "module Base { timedAction X { = , =, a = = b, }",
        "module Base { timedAction { time = } }",
        "module Base { timedAction X { a { b { } } time = 1, } }",
    ] {
        let _ = load(&[("a.txt", text)]);
    }
}
