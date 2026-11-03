//! Rules of ragdoll and physics hit reaction scripts on invented scripts (spec ragdolls.md; the cases mirror
//! experiment E31) and on the stock block names the spec lists.

use super::*;
use crate::items::ItemCatalog;
use crate::script::{ScriptFile, clean_script_text, modules_of_file};
use crate::test_support::file;

const ORIGIN: DefinitionOrigin<'static> = DefinitionOrigin {
    source_id: "pz-vanilla",
    file_name: "media/scripts/t.txt",
};

fn with_modules(text: &str, mut each: impl FnMut(&Block<'_>)) {
    let script_file: ScriptFile = file("pz-vanilla", "t.txt");
    let cleaned = clean_script_text(text);
    for module in modules_of_file(&cleaned, &script_file).unwrap() {
        each(&module);
    }
}

fn ragdolls(body: &str) -> RagdollCatalog {
    let mut reader = RagdollReader::default();
    with_modules(&format!("module Base {{ {body} }}"), |m| {
        reader.read_module(m, ORIGIN)
    });
    reader.finish()
}

fn hit_reactions(body: &str) -> HitReactionCatalog {
    let mut reader = HitReactionReader::default();
    with_modules(&format!("module Base {{ {body} }}"), |m| {
        reader.read_module(m, ORIGIN)
    });
    reader.finish(&ItemCatalog::default())
}

/// A block whose last entry is a good one, so that a bad entry before it is never the last (it would be lost).
fn ragdoll_block(name: &str, entries: &str) -> String {
    format!("ragdoll {name} {{ {entries} zzEnd = 1, }}")
}

fn present(name: &str, entries: &str) -> bool {
    ragdolls(&ragdoll_block(name, entries))
        .script(name)
        .is_some()
}

// Registration (G1 to G3)

#[test]
fn a_block_with_good_values_is_found_by_name_and_by_module_name() {
    let catalog = ragdolls(&ragdoll_block("X_anchor", "bone = 3, bodyPart = 2,"));
    assert!(catalog.script("X_anchor").is_some());
    assert!(catalog.script("Base.X_anchor").is_some());
    assert!(catalog.script("Y_anchor").is_none());
}

#[test]
fn the_kind_word_is_removed_wherever_it_occurs_in_the_name() {
    let catalog = ragdolls("ragdoll Zzragdoll_inner_anchor { bone = 1, zzEnd = 1, }");
    assert!(catalog.script("Zz_inner_anchor").is_some());
}

#[test]
fn enabled_other_than_true_leaves_the_script_out_but_its_records_stay() {
    for (entries, in_table) in [
        ("enabled = false,", false),
        ("enabled = yes,", false),
        ("enabled = TRUE,", true),
        ("enabled = ,", true),
        ("Enabled = false,", false),
        ("debugOnly = true,", false),
        ("debugOnly = abc,", true),
        ("DEBUGONLY = true,", false),
    ] {
        let catalog = ragdolls(&ragdoll_block("X_anchor", &format!("bone = 4, {entries}")));
        assert_eq!(catalog.script("X_anchor").is_some(), in_table, "{entries}");
        assert_eq!(
            catalog.anchors.len(),
            1,
            "{entries}: G9 records of disabled scripts"
        );
    }
}

#[test]
fn an_anchor_without_its_own_enabled_entry_is_not_enabled() {
    let catalog = ragdolls(&ragdoll_block("X_anchor", "bone = 4,"));
    assert!(!catalog.anchors[0].enabled);
    let catalog = ragdolls(&ragdoll_block("X_anchor", "bone = 4, enabled = TRUE,"));
    assert!(catalog.anchors[0].enabled);
}

// Routing (G5)

#[test]
fn the_name_text_decides_which_keys_are_read() {
    // A bad value of a key the route reads removes the script; a name with another route ignores that key.
    for (name, entries, kept) in [
        ("X_anchors", "bone = abc,", false),
        ("X_constraintY", "joint = abc,", false),
        ("X_bodydynamicsY", "linearDamping = abc,", false),
        ("X_ANCHOR", "bone = abc,", true),
        ("X_Bodydynamics", "linearDamping = abc,", true),
        ("Xanchor", "bone = abc,", true),
        ("X_constraint_anchor", "bone = abc,", true),
        ("X_constraint_anchor", "joint = abc,", false),
        ("X_bodypartinfo_anchor", "part = abc,", true),
        ("X_anchor_bodydynamics", "part = abc,", true),
        ("X_bodydynamics_bodypartinfo", "part = abc,", false),
        ("X_bodydynamics_bodypartinfo", "linearDamping = abc,", true),
        (
            "Plain",
            "bone = abc, radius = abc, joint = abc, part = abc,",
            true,
        ),
    ] {
        assert_eq!(present(name, entries), kept, "{name}: {entries}");
    }
}

#[test]
fn only_the_first_matching_route_gets_the_record() {
    let catalog = ragdolls(&format!(
        "{} {} {} {} {}",
        ragdoll_block("A_constraint_anchor", "joint = 1,"),
        ragdoll_block("B_anchor_bodydynamics", "bone = 2,"),
        ragdoll_block("C_bodypartinfo", "part = 3,"),
        ragdoll_block("D_bodydynamics", "part = 4,"),
        ragdoll_block("Unrouted", "part = 5,"),
    ));
    assert_eq!(catalog.constraints.len(), 1);
    assert_eq!(catalog.anchors.len(), 1);
    assert_eq!(catalog.body_part_infos.len(), 1);
    assert_eq!(catalog.body_dynamics.len(), 1);
    assert!(catalog.script("Unrouted").is_some());
}

// Entries (G6)

#[test]
fn an_entry_without_equals_or_without_a_value_fails_the_script() {
    for entries in ["bogusKey,", "bone =,", "bone = ,"] {
        assert!(!present("X_anchor", entries), "{entries}");
    }
    assert!(present("X_anchor", "bogusKey = 1,"));
}

#[test]
fn an_entry_is_cut_at_every_equals_and_the_second_piece_is_the_value() {
    let catalog = ragdolls(&ragdoll_block("X_anchor", "bone = 7 = abc,"));
    assert_eq!(catalog.anchors[0].bone, 7);
    assert!(!present("X_anchor", "bone = abc = 7,"));
}

#[test]
fn keys_compare_exactly_and_the_last_entry_without_a_comma_is_lost() {
    assert!(present("X_anchor", "Bone = abc,"));
    let catalog = ragdolls("ragdoll X_anchor { bone = 3, bone = abc }");
    assert_eq!(catalog.anchors[0].bone, 3);
}

#[test]
fn a_blank_boolean_reads_false_but_a_blank_number_fails() {
    assert!(present("X_anchor", "reverse = ,"));
    assert!(!present("X_anchor", "reverse =,"));
    let catalog = ragdolls(&ragdoll_block(
        "X_anchor",
        "reverse = no, original = 1, enabled = true,",
    ));
    assert_eq!(
        catalog.anchors[0],
        AnchorRecord {
            bone: 0,
            body_part: 0,
            reverse: false,
            original: false,
            enabled: true
        }
    );
}

#[test]
fn missing_keys_leave_zero_and_a_repeated_key_keeps_the_last_value() {
    let catalog = ragdolls(&ragdoll_block(
        "X_bodypartinfo",
        "radius = 1, radius = 2.5, offset = 1 2 3 4,",
    ));
    let info = catalog.body_part_infos[0];
    assert_eq!((info.radius, info.height, info.shape), (2.5, 0.0, 0));
    assert_eq!(info.offset, [1.0, 2.0, 3.0]);
    let catalog = ragdolls("ragdoll X_constraint { }");
    assert_eq!(catalog.constraints[0], ConstraintRecord::default());
}

#[test]
fn every_key_of_a_route_is_read() {
    let catalog = ragdolls(&ragdoll_block(
        "J_constraint",
        "joint = 2, constraintType = 5, constraintPartA = 0, constraintPartB = 3, constraintAxisA = 1 0 0, \
         constraintAxisB = 0 1 0, constraintPositionOffsetA = 0 0 1, constraintPositionOffsetB = 2 2 2, \
         constraintLimit = 0.5 0.5 0.5, constraintLimitExtended = 9 8 7,",
    ));
    let c = catalog.constraints[0];
    assert_eq!(
        (c.joint, c.constraint_type, c.part_a, c.part_b),
        (2, 5, 0, 3)
    );
    assert_eq!(c.axis_b, [0.0, 1.0, 0.0]);
    assert_eq!(c.limit_extended, [9.0, 8.0, 7.0]);
    let catalog = ragdolls(&ragdoll_block(
        "P_bodydynamics",
        "part = 2, linearDamping = 0.05, angularDamping = 0.85, deactivationTime = 0.8, \
         linearSleepingThreshold = 1.6, angularSleepingThreshold = 2.5, friction = 1.5, rollingFriction = 0.5,",
    ));
    let d = catalog.body_dynamics[0];
    assert_eq!(
        (d.part, d.linear_damping, d.rolling_friction),
        (2, 0.05, 0.5)
    );
}

// Repeated definitions (G6, G9)

#[test]
fn a_script_defined_twice_adds_one_record_per_good_definition() {
    let catalog = ragdolls(
        "ragdoll X_anchor { bone = 1, zzEnd = 1, } ragdoll X_anchor { bone = 2, zzEnd = 1, }",
    );
    let bones: Vec<i32> = catalog.anchors.iter().map(|a| a.bone).collect();
    assert_eq!(bones, vec![1, 2]);
    assert_eq!(
        catalog
            .script("X_anchor")
            .unwrap()
            .identity
            .loaded_body_count(),
        4
    );
}

#[test]
fn a_bad_definition_removes_the_script_whichever_comes_first() {
    for body in [
        "ragdoll X_anchor { bone = abc, zzEnd = 1, } ragdoll X_anchor { bone = 2, zzEnd = 1, }",
        "ragdoll X_anchor { bone = 1, zzEnd = 1, } ragdoll X_anchor { bone = abc, zzEnd = 1, }",
    ] {
        let catalog = ragdolls(body);
        assert!(catalog.script("X_anchor").is_none());
        assert_eq!(catalog.problems.len(), 1);
    }
    // The earlier good definition has already added its record.
    let catalog = ragdolls(
        "ragdoll X_anchor { bone = 1, zzEnd = 1, } ragdoll X_anchor { bone = abc, zzEnd = 1, }",
    );
    assert_eq!(catalog.anchors.len(), 1);
}

// List order (G10)

/// F1, F2: the 66 stock block names.
fn stock_ragdoll_names() -> Vec<String> {
    let parts = [
        "PELVIS",
        "SPINE",
        "HEAD",
        "LEFT_UPPER_LEG",
        "LEFT_LOWER_LEG",
        "RIGHT_UPPER_LEG",
        "RIGHT_LOWER_LEG",
        "LEFT_UPPER_ARM",
        "LEFT_LOWER_ARM",
        "RIGHT_UPPER_ARM",
        "RIGHT_LOWER_ARM",
    ];
    let joints = [
        "PELVIS_SPINE",
        "SPINE_HEAD",
        "LEFT_HIP",
        "LEFT_KNEE",
        "RIGHT_HIP",
        "RIGHT_KNEE",
        "LEFT_SHOULDER",
        "LEFT_ELBOW",
        "RIGHT_SHOULDER",
        "RIGHT_ELBOW",
    ];
    let bones = [
        "Dummy01",
        "Bip01",
        "Bip01_Pelvis",
        "Bip01_Spine",
        "Bip01_Spine1",
        "Bip01_Neck",
        "Bip01_Head",
        "Bip01_L_Clavicle",
        "Bip01_L_UpperArm",
        "Bip01_L_Forearm",
        "Bip01_L_Hand",
        "Bip01_L_Finger0",
        "Bip01_L_Finger1",
        "Bip01_R_Clavicle",
        "Bip01_R_UpperArm",
        "Bip01_R_Forearm",
        "Bip01_R_Hand",
        "Bip01_R_Finger0",
        "Bip01_R_Finger1",
        "Bip01_BackPack",
        "Bip01_L_Thigh",
        "Bip01_L_Calf",
        "Bip01_L_Foot",
        "Bip01_L_Toe0",
        "Bip01_R_Thigh",
        "Bip01_R_Calf",
        "Bip01_R_Foot",
        "Bip01_R_Toe0",
        "Bip01_DressFront",
        "Bip01_DressFront02",
        "Bip01_DressBack",
        "Bip01_DressBack02",
        "Bip01_Prop1",
        "Bip01_Prop2",
    ];
    let mut names = Vec::new();
    names.extend(parts.iter().map(|p| format!("BODYPART_{p}_bodydynamics")));
    names.extend(parts.iter().map(|p| format!("BODYPART_{p}_bodypartinfo")));
    names.extend(joints.iter().map(|j| format!("JOINT_{j}_constraint")));
    names.extend(bones.iter().map(|b| format!("{b}_anchor")));
    names
}

#[test]
fn lists_follow_the_hash_order_of_all_block_names_of_the_module() {
    let names = stock_ragdoll_names();
    assert_eq!(names.len(), 66);
    // Each record carries its block's number in `part`, `joint` or `bone`, so the order can be read back.
    let blocks: String = names
        .iter()
        .enumerate()
        .map(|(n, name)| ragdoll_block(name, &format!("part = {n}, joint = {n}, bone = {n},")))
        .collect();
    let catalog = ragdolls(&blocks);
    let name_of = |n: i32| names[usize::try_from(n).unwrap()].as_str();
    // G10: the first record of each list.
    assert_eq!(
        name_of(catalog.body_dynamics[0].part),
        "BODYPART_LEFT_UPPER_ARM_bodydynamics"
    );
    assert_eq!(
        name_of(catalog.body_part_infos[0].part),
        "BODYPART_RIGHT_LOWER_ARM_bodypartinfo"
    );
    assert_eq!(
        name_of(catalog.constraints[0].joint),
        "JOINT_RIGHT_KNEE_constraint"
    );
    assert_eq!(name_of(catalog.anchors[0].bone), "Bip01_R_Finger0_anchor");
    assert_eq!(catalog.table.len(), 66);
}

#[test]
fn a_block_that_fails_or_is_disabled_still_counts_toward_the_hash_table_size() {
    // Sixteen names fit a table of 16 buckets only up to 12: with a thirteenth block (even a failing one) the
    // table has 32 buckets and the order of the others changes.
    let good: Vec<String> = (0..12).map(|n| format!("Q{n}_anchor")).collect();
    let order = |extra: Option<&str>| {
        let mut blocks: String = good
            .iter()
            .enumerate()
            .map(|(n, name)| ragdoll_block(name, &format!("bone = {n},")))
            .collect();
        if let Some(extra) = extra {
            blocks.push_str(extra);
        }
        ragdolls(&blocks)
            .anchors
            .iter()
            .map(|a| a.bone)
            .collect::<Vec<_>>()
    };
    let small = order(None);
    let large = order(Some("ragdoll Zfail_anchor { bone = abc, }"));
    assert_ne!(small, large);
    assert_eq!(small.len(), 12);
}

// Physics hit reactions (P1 to P4)

fn eleven(prefix: &str, value: f32) -> String {
    (0..11)
        .map(|n| format!("{prefix}_{n} = {value}, "))
        .collect()
}

fn hit_present(name: &str, entries: &str) -> bool {
    hit_reactions(&format!(
        "physicsHitReaction {name} {{ {entries} zzEnd = 1, }}"
    ))
    .script(name)
    .is_some()
}

#[test]
fn eleven_and_eleven_values_pass_and_a_twelfth_of_either_kind_fails() {
    let full = format!("{}{}", eleven("impulse", 5.0), eleven("upwardImpulse", 2.0));
    assert!(hit_present("ZzH", &full));
    assert!(!hit_present("ZzH", &format!("{full} impulse_extra = 1.0,")));
    assert!(!hit_present(
        "ZzH",
        &format!("{full} upwardImpulse_extra = 1.0,")
    ));
    assert!(!hit_present(
        "ZzH",
        &format!("{full} upwardimpulse_extra = 1.0,")
    ));
    assert!(hit_present("ZzH", "impulse_head = 1, impulse_spine = 2,"));
    assert!(hit_present("ZzH", ""));
}

#[test]
fn keys_are_matched_by_the_text_they_contain_and_values_go_by_order() {
    let catalog = hit_reactions(
        "physicsHitReaction ZzH { impulse_a = 1.0, myimpulse_b = 2.0, upwardImpulse_x = 7.5, \
         Impulse_c = abc, bogus = abc, upwardImpulse_impulse_x = 3.0, zzEnd = 1, }",
    );
    let values = catalog.records[0].values;
    // The key holding both texts counts as a forward value.
    assert_eq!(values.forward[..3], [1.0, 2.0, 3.0]);
    assert_eq!(values.upward[..2], [7.5, 0.0]);
    assert_eq!(values.forward[3], 0.0);
}

#[test]
fn bad_values_and_entries_without_a_value_fail_but_other_keys_are_not_read() {
    for entries in [
        "impulse_head = abc,",
        "upwardImpulse_head = abc,",
        "impulse_head =,",
        "bogus,",
        "impulse_head = ,",
    ] {
        assert!(!hit_present("ZzH", entries), "{entries}");
    }
    assert!(hit_present("ZzH", "Impulse_head = abc,"));
    assert!(hit_present("ZzH", "bogus = abc,"));
    assert!(hit_present(
        "ZzH",
        "impulse_head = 5f, upwardImpulse_head = 1e1, impulse_x = NaN,"
    ));
}

#[test]
fn a_hit_reaction_defined_twice_is_two_records_and_the_first_one_wins_the_lookup() {
    let catalog = hit_reactions(
        "physicsHitReaction bullets_9mm { impulse_pelvis = 1.0, upwardImpulse_pelvis = 2.0, zzEnd = 1, } \
         physicsHitReaction bullets_9mm { impulse_pelvis = 9.0, zzEnd = 1, }",
    );
    assert_eq!(catalog.records.len(), 2);
    assert_eq!(
        catalog.impulses(HitBy::AmmoType("base:bullets_9mm"), 0),
        (1.0, 2.0)
    );
}

#[test]
fn lookup_falls_back_to_80_and_40() {
    let catalog =
        hit_reactions("physicsHitReaction bullets_9mm { impulse_pelvis = 1.0, zzEnd = 1, }");
    assert_eq!(
        catalog.impulses(HitBy::AmmoType("base:bullets_357"), 2),
        (80.0, 40.0)
    );
    assert_eq!(
        catalog.impulses(HitBy::PhysicsObject("Base.Molotov"), 0),
        (80.0, 40.0)
    );
    assert_eq!(
        catalog.impulses(HitBy::AmmoType("base:bullets_9mm"), 11),
        (80.0, 40.0)
    );
}

#[test]
fn a_name_that_is_no_ammo_type_names_an_item_by_full_type() {
    let catalog = hit_reactions(
        "physicsHitReaction PipeBomb { impulse_pelvis = 3.0, zzEnd = 1, } \
         physicsHitReaction Other.Bomb { impulse_pelvis = 4.0, zzEnd = 1, }",
    );
    // No item catalog here: the names resolve to `???.<name>` or are kept with their module.
    assert_eq!(catalog.records.len(), 2);
    assert!(
        catalog
            .records
            .iter()
            .any(|r| r.source == HitSource::Item("???.PipeBomb".into()))
    );
}

#[test]
fn hit_reactions_are_listed_in_hash_order() {
    // P3: the spec's stock order; names sharing a bucket keep the order they are met in.
    let names = [
        "shotgun_shells",
        "bullets_38",
        "bullets_223",
        "bullets_9mm",
        "bullets_45",
        "bullets_556",
        "PipeBomb",
        "bullets_44",
        "Aerosolbomb",
        "bullets_308",
    ];
    let blocks: String = names
        .iter()
        .enumerate()
        .map(|(n, name)| {
            format!("physicsHitReaction {name} {{ impulse_pelvis = {n}, zzEnd = 1, }}")
        })
        .collect();
    let catalog = hit_reactions(&blocks);
    let listed: Vec<&str> = catalog
        .table
        .iter()
        .map(|s| s.identity.name.as_str())
        .collect();
    assert_eq!(listed, names);
}
