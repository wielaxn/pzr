//! Sound rules on invented scripts (spec sounds.md; cases mirror experiment E28).

use crate::LoadedScripts;
use crate::sound_scripts::SoundScript;
use crate::test_support::load;

fn sound<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l SoundScript> {
    loaded
        .sounds
        .sounds
        .iter()
        .find(|s| s.identity.name == name)
}

fn names(loaded: &LoadedScripts) -> Vec<&str> {
    loaded
        .sounds
        .sounds
        .iter()
        .map(|s| s.identity.name.as_str())
        .collect()
}

#[test]
fn a_full_sound_sets_every_value() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound Full { category = Item, loop = TRUE, master = Ambient, is3D = false, maxInstancesPerEmitter = 3, \
         clip { event = Ev/A, file = f.wav, volume = 0.5, pitch = 1.5, distanceMin = 2, distanceMax = 40, stopImmediate = false, } } }",
    )]);
    let s = sound(&loaded, "Full").unwrap();
    assert_eq!(
        (s.category.as_str(), s.looped, s.master.as_str()),
        ("Item", true, "Ambient")
    );
    let c = &s.clips[0];
    assert_eq!(
        (c.event.as_deref(), c.file.as_deref()),
        (Some("Ev/A"), Some("f.wav"))
    );
    assert_eq!(
        (c.volume, c.pitch, c.min_distance(), c.max_distance()),
        (0.5, 1.5, 2, 40)
    );
    assert!(c.stop_immediate);
    assert_eq!(s.max_distance_of_clips(), 40);
}

#[test]
fn defaults_of_a_sound_and_a_clip() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound Plain { clip { } } sound OnlyMin { clip { distanceMin = 5, } } }",
    )]);
    let s = sound(&loaded, "Plain").unwrap();
    assert_eq!(
        (s.category.as_str(), s.looped, s.master.as_str()),
        ("General", false, "Primary")
    );
    let c = &s.clips[0];
    assert_eq!(
        (
            c.volume,
            c.pitch,
            c.distance_min,
            c.distance_max,
            c.stop_immediate
        ),
        (1.0, 1.0, None, None, false)
    );
    assert_eq!((c.min_distance(), c.max_distance()), (10, 10));
    assert_eq!(
        sound(&loaded, "OnlyMin").unwrap().max_distance_of_clips(),
        0
    );
}

#[test]
fn an_entry_is_cut_at_every_equals_and_keys_are_case_sensitive() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound Odd { Category = Ignored, category = Cat = Extra, clip { Event = no, event = A=B, } } \
         sound Blank { category = , clip { } } }",
    )]);
    let s = sound(&loaded, "Odd").unwrap();
    assert_eq!(s.category, "Cat");
    assert_eq!(s.clips[0].event.as_deref(), Some("A"));
    assert_eq!(sound(&loaded, "Blank").unwrap().category, "");
}

#[test]
fn text_after_the_last_comma_is_lost() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound Lost { clip { event = A, file = f } loop = true } sound Fine { loop = true, clip { } } }",
    )]);
    assert!(sound(&loaded, "Lost").is_some_and(|s| !s.looped && s.clips[0].file.is_none()));
    assert!(sound(&loaded, "Fine").unwrap().looped);
}

#[test]
fn entries_without_a_value_and_bad_values_remove_the_sound() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound NoEq { category, clip { } } sound NothingAfter { category=, clip { } } \
         sound BadMaster { master = primary, clip { } } sound BadVolume { clip { volume = loud, } } \
         sound BadDistance { clip { distanceMax = 1.5, } } sound ClipNoValue { clip { event, } } \
         sound BadInstances { maxInstancesPerEmitter = many, clip { } } sound Ok { master = VehicleEngine, clip { distanceMin = -3, } } }",
    )]);
    let mut survivors = names(&loaded);
    survivors.sort_unstable();
    assert_eq!(survivors, ["BadInstances", "Ok"]);
    assert_eq!(
        sound(&loaded, "Ok").unwrap().clips[0].distance_min,
        Some(-3)
    );
    assert_eq!(loaded.sounds.problems.len(), 6);
}

#[test]
fn a_sound_defined_again_is_replaced_completely() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { sound Dup { category = First, loop = true, master = Music, clip { event = A, } clip { event = B, } } }",
        ),
        ("b.txt", "module Base { sound Dup { clip { event = C, } } }"),
    ]);
    let s = sound(&loaded, "Dup").unwrap();
    assert_eq!(
        (
            s.category.as_str(),
            s.looped,
            s.master.as_str(),
            s.clips.len()
        ),
        ("General", false, "Primary", 1)
    );
    assert_eq!(s.clips[0].event.as_deref(), Some("C"));
    assert_eq!(s.identity.loaded_body_count(), 4);
}

#[test]
fn a_sound_without_a_clip_stays_listed_but_is_not_in_the_table() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound NoClip { category = Zz, } sound Other { category = Zz, other { event = x, } } sound Has { category = Zz, clip { } } }",
    )]);
    assert_eq!(loaded.sounds.sounds.len(), 3);
    assert!(!loaded.sounds.is_known("NoClip") && !loaded.sounds.is_known("Other"));
    assert!(loaded.sounds.is_known("Has"));
    assert_eq!(loaded.sounds.sounds_in_category("Zz"), ["Has"]);
}

#[test]
fn categories_are_sorted_and_list_their_sounds_in_table_order() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound s1 { category = C, clip { } } sound s2 { category = B, clip { } } sound s3 { category = A, clip { } } \
         sound s4 { category = B, clip { } } }",
    )]);
    assert_eq!(loaded.sounds.categories(), ["A", "B", "C"]);
    let table: Vec<_> = loaded
        .sounds
        .table()
        .map(|s| s.identity.name.as_str())
        .collect();
    let in_b: Vec<_> = table
        .iter()
        .filter(|n| **n == "s2" || **n == "s4")
        .copied()
        .collect();
    assert_eq!(loaded.sounds.sounds_in_category("B"), in_b);
}

#[test]
fn the_same_sound_name_in_two_modules_replaces_the_table_entry_in_its_place() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound Same { category = One, clip { } } sound After { category = One, clip { } } } \
         module Mod { sound Same { category = Two, clip { } } }",
    )]);
    let table: Vec<_> = loaded
        .sounds
        .table()
        .map(|s| (s.identity.module.as_str(), s.identity.name.as_str()))
        .collect();
    assert_eq!(table.len(), 2);
    assert!(table.contains(&("Mod", "Same")) && table.contains(&("Base", "After")));
    assert_eq!(loaded.sounds.categories(), ["One", "Two"]);
}

#[test]
fn disabled_sounds_are_not_listed_or_known() {
    let loaded = load(&[(
        "a.txt",
        "module Base { sound Off { Enabled = false, clip { } } sound On { clip { } } }",
    )]);
    assert_eq!(names(&loaded), ["On"]);
    assert!(!loaded.sounds.is_known("Off"));
}

#[test]
fn garbage_scripts_do_not_panic() {
    for text in [
        "module Base { sound",
        "module Base { sound X { clip { clip { } } = , == , }",
        "module Base { sound { event = } }",
        "module Base { sound X { clip { a = = = , } loop } }",
    ] {
        let _ = load(&[("a.txt", text)]);
    }
}
