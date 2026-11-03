//! Rules of the small script kinds on invented scripts (spec small-kinds.md; cases mirror experiment E30).

use crate::LoadedScripts;
use crate::small_kinds::{FrameCommand, Mannequin, SoundTimeline};
use crate::test_support::load;

fn scripts(text: &str) -> LoadedScripts {
    load(&[("s.txt", &format!("module Base {{ {text} }}"))])
}

fn mannequin<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l Mannequin> {
    loaded.small_kinds.mannequin(name)
}

fn timeline<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l SoundTimeline> {
    loaded.small_kinds.sound_timeline(name)
}

// Mannequins

#[test]
fn a_mannequin_sets_its_values_and_female_defaults_to_true() {
    let loaded = scripts(
        "mannequin Full { female = false, model = M, texture = T, animSet = S, animState = A, pose = P, outfit = O, } \
         mannequin Bare { }",
    );
    let full = mannequin(&loaded, "Full").unwrap();
    assert!(!full.female);
    let texts = [
        &full.model,
        &full.texture,
        &full.anim_set,
        &full.anim_state,
        &full.pose,
        &full.outfit,
    ];
    let texts: Vec<_> = texts.iter().map(|t| t.as_deref()).collect();
    assert_eq!(
        texts,
        vec![
            Some("M"),
            Some("T"),
            Some("S"),
            Some("A"),
            Some("P"),
            Some("O")
        ]
    );
    let bare = mannequin(&loaded, "Bare").unwrap();
    assert!(bare.female && bare.model.is_none());
}

#[test]
fn female_is_true_for_true_one_and_one_point_zero_only() {
    let loaded = scripts(
        "mannequin A { female = TRUE, } mannequin B { female = 1, } mannequin C { female = 1.0, } \
         mannequin D { female = yes, } mannequin E { female = FALSE, } mannequin F { female = , model = After, }",
    );
    let female = |n: &str| mannequin(&loaded, n).unwrap().female;
    assert_eq!(
        [
            female("A"),
            female("B"),
            female("C"),
            female("D"),
            female("E"),
            female("F")
        ],
        [true, true, true, false, false, false]
    );
    assert_eq!(
        mannequin(&loaded, "F").unwrap().model.as_deref(),
        Some("After")
    );
}

#[test]
fn an_empty_text_value_overwrites_the_earlier_value_and_equals_stay_in_the_value() {
    let loaded = scripts("mannequin A { model = First, model = , texture = a=b, POSE = Up, }");
    let m = mannequin(&loaded, "A").unwrap();
    assert_eq!(
        (m.model.as_deref(), m.texture.as_deref(), m.pose.as_deref()),
        (None, Some("a=b"), Some("Up"))
    );
}

#[test]
fn a_repeated_mannequin_clears_the_texts_and_keeps_female() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { mannequin R { female = false, model = One, pose = P, texture = T1, } }",
        ),
        ("b.txt", "module Base { mannequin R { texture = T2, } }"),
    ]);
    let m = mannequin(&loaded, "R").unwrap();
    assert_eq!(
        (
            m.female,
            m.model.as_deref(),
            m.pose.as_deref(),
            m.texture.as_deref()
        ),
        (false, None, None, Some("T2"))
    );
}

#[test]
fn mannequins_are_listed_sorted_by_name_ignoring_case_and_names_may_hold_spaces() {
    let loaded = scripts(
        "mannequin b { } mannequin A { } mannequin Zz Mq Spaced { } mannequin C { } mannequin a2 { } mannequin Gone { enabled = false, }",
    );
    let names: Vec<&str> = loaded
        .small_kinds
        .mannequins
        .iter()
        .map(|m| m.identity.name.as_str())
        .collect();
    assert_eq!(names, vec!["A", "a2", "b", "C", "Zz Mq Spaced"]);
}

// Sound timelines

#[test]
fn timeline_positions_keep_case_and_read_integers() {
    let loaded = scripts(
        "soundTimeline Object/Fridge/Running { ElectricityOn = 3500, idle = -5, Spaced =   42  , Float = 1.5, \
         Words = abc, Blank = , Huge = 99999999999, ElectricityOn = 10, electricityon = 7, }",
    );
    let t = timeline(&loaded, "Object/Fridge/Running").unwrap();
    assert_eq!(t.position("ElectricityOn"), 10);
    assert_eq!(t.position("electricityon"), 7);
    assert_eq!(t.position("idle"), -5);
    assert_eq!(t.position("Spaced"), 42);
    for zero in ["Float", "Words", "Blank", "Huge"] {
        assert_eq!(t.position(zero), 0, "{zero}");
    }
    assert_eq!(t.position("missing"), -1);
}

#[test]
fn a_repeated_timeline_clears_its_positions() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { soundTimeline T/One { first = 1, second = 2, } }",
        ),
        (
            "b.txt",
            "module Base { soundTimeline T/One { other = 3, } }",
        ),
    ]);
    let t = timeline(&loaded, "T/One").unwrap();
    assert_eq!((t.position("first"), t.position("other")), (-1, 3));
}

#[test]
fn timelines_are_listed_in_hash_order() {
    let loaded = scripts("soundTimeline q { } soundTimeline a { }");
    let names: Vec<&str> = loaded
        .small_kinds
        .sound_timelines
        .iter()
        .map(|t| t.identity.name.as_str())
        .collect();
    assert_eq!(names, vec!["q", "a"]);
}

// Clocks

#[test]
fn a_clock_with_hands_reads_them_and_a_replacement_only_clock_does_not() {
    let loaded = scripts(
        "clock Hands { replacementSprite = spr, north = 1, handOffset = 0.5  0.25 0.75, \
         hand hour { length = 0.14, thickness = 0.02, texture = Hour, rgba = 1 0.5 0 1, textureInfo = 10 20 5 5, } \
         hand MINUTE { length = 0.2, } hand second { length = 9, } } \
         clock Swap { replacementSprite = other, } clock Odd { handOffset = 1 2, }",
    );
    let clock = |n: &str| {
        loaded
            .small_kinds
            .clocks
            .iter()
            .find(|c| c.identity.name == n)
            .unwrap()
    };
    let hands = clock("Hands");
    assert_eq!(
        (
            hands.replacement_sprite.as_deref(),
            hands.north,
            hands.hand_offset
        ),
        (Some("spr"), true, [0.5, 0.25, 0.75])
    );
    assert!(!hands.replacement_only);
    assert_eq!(
        (hands.hour_hand.length, hands.hour_hand.thickness),
        (0.14, 0.02)
    );
    assert_eq!(hands.hour_hand.texture_file, "media/textures/Hour.png");
    assert_eq!(hands.hour_hand.rgba, [1.0, 0.5, 0.0, 1.0]);
    assert_eq!(hands.hour_hand.texture_info, [10.0, 20.0, 0.5, 0.25]);
    assert_eq!(
        (
            hands.minute_hand.length,
            hands.minute_hand.texture_file.as_str()
        ),
        (0.2, "white.png")
    );
    assert!(clock("Swap").replacement_only);
    assert_eq!(clock("Odd").hand_offset, [0.0; 3]);
}

#[test]
fn a_repeated_clock_clears_its_sprite_offset_and_north() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { clock C { replacementSprite = one, north = true, handOffset = 1 1 1, hand hour { length = 3, } } }",
        ),
        (
            "b.txt",
            "module Base { clock C { replacementSprite = two, hand hour { thickness = 1, } } }",
        ),
    ]);
    let c = &loaded.small_kinds.clocks[0];
    assert_eq!(
        (c.replacement_sprite.as_deref(), c.north, c.hand_offset),
        (Some("two"), false, [0.0; 3])
    );
    assert_eq!((c.hour_hand.length, c.hour_hand.thickness), (1.0, 1.0));
}

// Physics shapes

#[test]
fn a_physics_shape_reads_pieces_between_single_spaces_and_scales_with_undo_core_scale() {
    let loaded = scripts(
        "physicsShape S { mesh = physics/ramp10|Segment1, translate = 0 1.5 x, rotate = 0 180 0, scale = 3, allMeshes = TRUE, \
         postProcess = pp, undoCoreScale = true, }",
    );
    let s = &loaded.small_kinds.physics_shapes[0];
    assert_eq!(
        (s.mesh.as_deref(), s.translate, s.rotate),
        (
            Some("physics/ramp10|Segment1"),
            [0.0, 1.5, 0.0],
            [0.0, 180.0, 0.0]
        )
    );
    assert!(s.all_meshes);
    assert_eq!(s.final_scale(), 3.0 * 0.666_666_7);
}

#[test]
fn a_physics_shape_with_a_missing_piece_or_bad_scale_is_dropped_and_nothing_is_reset() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { physicsShape Short { translate = 1 2, } physicsShape Bad { scale = big, } physicsShape Keep { mesh = m, scale = 2, } physicsShape Wide { translate = 1  2 3, } }",
        ),
        (
            "b.txt",
            "module Base { physicsShape Keep { translate = 1 1 1, } }",
        ),
    ]);
    let names: Vec<&str> = loaded
        .small_kinds
        .physics_shapes
        .iter()
        .map(|s| s.identity.name.as_str())
        .collect();
    assert!(!names.contains(&"Short") && !names.contains(&"Bad"));
    let keep = loaded
        .small_kinds
        .physics_shapes
        .iter()
        .find(|s| s.identity.name == "Keep")
        .unwrap();
    assert_eq!(
        (keep.mesh.as_deref(), keep.scale, keep.translate),
        (Some("m"), 2.0, [1.0; 3])
    );
    let wide = loaded
        .small_kinds
        .physics_shapes
        .iter()
        .find(|s| s.identity.name == "Wide")
        .unwrap();
    assert_eq!(wide.translate, [1.0, 0.0, 2.0]);
}

// Animation meshes

#[test]
fn an_animation_mesh_appends_lists_and_a_repeat_clears_the_file_and_lists_only() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { animationsMesh M { meshFile = One, animationDirectory = d1, animationDirectory = d2, animationPrefix = p, keepMeshAnimations = true, postProcess = x, } }",
        ),
        (
            "b.txt",
            "module Base { animationsMesh M { animationDirectory = d3, } }",
        ),
    ]);
    let m = &loaded.small_kinds.animation_meshes[0];
    assert_eq!(
        (
            m.mesh_file.as_deref(),
            m.animation_directories.clone(),
            m.animation_prefixes.len()
        ),
        (None, vec!["d3".to_owned()], 0)
    );
    assert_eq!(
        (m.keep_mesh_animations, m.post_process.as_deref()),
        (true, Some("x"))
    );
}

// Engine RPM tables

#[test]
fn an_engine_rpm_table_reads_up_to_eight_stages() {
    let stage = "data { gearChange = 3000, afterGearChange = 2000, } ";
    let loaded = scripts(&format!(
        "vehicleEngineRPM Ok {{ VERSION = 1, {} }} vehicleEngineRPM Nine {{ VERSION = 1, {} }} \
         vehicleEngineRPM Zero {{ VERSION = 0, data {{ gearChange = x, }} }}",
        stage.repeat(8),
        stage.repeat(9)
    ));
    let tables = &loaded.small_kinds.engine_rpm_tables;
    let find = |n: &str| tables.iter().find(|t| t.identity.name == n);
    assert_eq!(find("Ok").unwrap().stages.len(), 8);
    assert_eq!(find("Ok").unwrap().stages[0].gear_change, 3000.0);
    assert!(find("Nine").is_none());
    assert_eq!(find("Zero").unwrap().stages[0].gear_change, 0.0);
}

#[test]
fn an_engine_rpm_table_with_a_bad_version_block_or_key_is_dropped() {
    let loaded = scripts(
        "vehicleEngineRPM V2 { VERSION = 2, } vehicleEngineRPM Lower { version = 5, } vehicleEngineRPM Word { VERSION = x, } \
         vehicleEngineRPM Other { VERSION = 1, extra { } } vehicleEngineRPM Key { data { gearChange = 1, bogus = 2, } } \
         vehicleEngineRPM Nested { data { inner { } } } vehicleEngineRPM Fine { data { GEARCHANGE = 4, } }",
    );
    let names: Vec<&str> = loaded
        .small_kinds
        .engine_rpm_tables
        .iter()
        .map(|t| t.identity.name.as_str())
        .collect();
    assert_eq!(names, vec!["Lower", "Fine"]);
}

// Runtime animations

#[test]
fn a_runtime_animation_keeps_its_commands_in_order() {
    let loaded = scripts(
        "animation Run { CopyFrame { frame = 1, source = Bob, sourceFrame = 2, } \
         CopyFrames { frame = 3, source = Bob, sourceFrame1 = 4, sourceFrame2 = x, } Unknown { } }",
    );
    assert_eq!(
        loaded.small_kinds.runtime_animations[0].commands,
        vec![
            FrameCommand::CopyFrame {
                frame: 1,
                source: "Bob".to_owned(),
                source_frame: 2
            },
            FrameCommand::CopyFrames {
                frame: 3,
                source: "Bob".to_owned(),
                first_source_frame: 4,
                last_source_frame: 0
            },
        ]
    );
}

// Shared rules

#[test]
fn enabled_and_debug_only_hide_every_small_kind() {
    let loaded = scripts(
        "mannequin M { enabled = false, } soundTimeline T { DebugOnly = true, } clock C { enabled = FALSE, } \
         physicsShape P { enabled = false, } animationsMesh A { enabled = false, } vehicleEngineRPM R { enabled = false, } \
         animation N { enabled = false, }",
    );
    let kinds = &loaded.small_kinds;
    assert!(
        kinds.mannequins.is_empty() && kinds.sound_timelines.is_empty() && kinds.clocks.is_empty()
    );
    assert!(kinds.physics_shapes.is_empty() && kinds.animation_meshes.is_empty());
    assert!(kinds.engine_rpm_tables.is_empty() && kinds.runtime_animations.is_empty());
}

#[test]
fn the_character_after_a_nested_close_is_skipped_in_kinds_with_nested_blocks() {
    let loaded =
        scripts("clock C { hand hour { length = 2, }, north = true, replacementSprite = s, }");
    let c = &loaded.small_kinds.clocks[0];
    assert_eq!(
        (c.north, c.replacement_sprite.as_deref()),
        (false, Some("s"))
    );
}

#[test]
fn each_definition_adds_two_bodies_and_names_lose_the_kind_word() {
    let loaded = load(&[
        ("a.txt", "module Base { mannequin Aman { } }"),
        ("b.txt", "module Base { mannequin Aman { } }"),
    ]);
    let m = mannequin(&loaded, "Aman").unwrap();
    assert_eq!(m.identity.loaded_body_count(), 4);
    assert!(mannequin(&scripts("mannequin mannequinX mannequin { }"), "X").is_some());
}

#[test]
fn malformed_small_kind_text_never_panics() {
    for text in [
        "mannequin",
        "mannequin { }",
        "soundTimeline",
        "clock",
        "clock { hand { } hand hour { textureInfo = , } }",
        "clock C { hand hour { textureInfo = 0 0 1 1, rgba = 1, } handOffset = , }",
        "physicsShape S { translate = , rotate = , }",
        "vehicleEngineRPM",
        "vehicleEngineRPM R { data }",
        "animation",
        "animation A { CopyFrame }",
        "animationsMesh \u{1F680} { meshFile = \u{e9}, }",
        "mannequin M { }}}} ",
        "clock C { hand hour { ",
        "mannequin M { model = =, = =, ,, }",
    ] {
        let _ = scripts(text);
        let _ = load(&[("s.txt", text)]);
    }
}
