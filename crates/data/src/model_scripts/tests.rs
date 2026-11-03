//! Model rules on invented scripts (spec models.md; cases mirror experiment E27).

use crate::LoadedScripts;
use crate::model_scripts::ModelScript;
use crate::script::ScriptFile;
use crate::test_support::{file, load};

fn model<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l ModelScript> {
    loaded
        .models
        .models
        .iter()
        .find(|m| m.identity.name == name)
}

fn names(loaded: &LoadedScripts) -> Vec<&str> {
    loaded
        .models
        .models
        .iter()
        .map(|m| m.identity.name.as_str())
        .collect()
}

#[test]
fn a_full_model_sets_every_value() {
    let loaded = load(&[(
        "Gen/Models_A.txt",
        "module Base { model Full { mesh = Meshes/M, texture = Tex/T, shader = Glow, static = FALSE, scale = 0.5, \
         attachment Hand { bone = Bip01, offset = 1 2.5 -3, rotate = 0 0 90, scale = 2, } } }",
    )]);
    let m = model(&loaded, "Full").unwrap();
    assert_eq!(
        (m.mesh.as_deref(), m.texture_name(), m.shader_name()),
        (Some("Meshes/M"), Some("Tex/T"), "Glow")
    );
    assert!(!m.is_static);
    assert_eq!(m.full_type(), "Base.Full");
    assert_eq!(m.file_name(), "media/scripts/gen/models_a.txt");
    let a = &m.attachments[0];
    assert_eq!(
        (
            a.id.as_str(),
            a.bone.as_deref(),
            a.offset,
            a.rotate,
            a.scale
        ),
        (
            "Hand",
            Some("Bip01"),
            [1.0, 2.5, -3.0],
            [0.0, 0.0, 90.0],
            2.0
        )
    );
}

#[test]
fn texture_falls_back_to_the_mesh_and_shader_to_the_basic_effect() {
    let loaded = load(&[(
        "a.txt",
        "module Base { model OnlyMesh { mesh = M, } model Blank { mesh = M, texture = , shader = , } model Nothing { } }",
    )]);
    for name in ["OnlyMesh", "Blank"] {
        let m = model(&loaded, name).unwrap();
        assert_eq!(
            (m.texture_name(), m.shader_name()),
            (Some("M"), "basicEffect")
        );
    }
    let nothing = model(&loaded, "Nothing").unwrap();
    assert_eq!(
        (
            nothing.texture_name(),
            nothing.mesh.as_ref(),
            nothing.is_static
        ),
        (None, None, true)
    );
}

#[test]
fn model_keys_ignore_case_but_attachment_keys_do_not() {
    let loaded = load(&[(
        "a.txt",
        "module Base { model Upper { MESH = M, Static = no, Scale = 3, attachment A { Offset = 1 2 3, BONE = b, Scale = 4, bone = low, } } }",
    )]);
    let m = model(&loaded, "Upper").unwrap();
    assert_eq!(
        (m.mesh.as_deref(), m.is_static, m.scale),
        (Some("M"), false, 3.0)
    );
    let a = &m.attachments[0];
    assert_eq!(
        (a.bone.as_deref(), a.offset, a.scale),
        (Some("low"), [0.0; 3], 1.0)
    );
}

#[test]
fn a_last_entry_without_a_comma_is_lost() {
    let loaded = load(&[(
        "a.txt",
        "module Base { model Last { mesh = M, texture = T } }",
    )]);
    assert_eq!(model(&loaded, "Last").unwrap().texture_name(), Some("M"));
}

#[test]
fn bad_scales_numbers_and_ids_remove_the_model() {
    let loaded = load(&[(
        "a.txt",
        "module Base { model BadScale { scale = big, } model Few { attachment A { offset = 1 2, } } \
         model Double { attachment A { offset = 1  2 3, } } model Tabs { attachment A { rotate = 1\t2\t3, } } \
         model BadNumber { attachment A { offset = 1 2 x, } } model NoId { attachment { bone = b, } } \
         model Eq { attachment A { offset = 1 2 3=4, } } model Ok { attachment A { offset = 1 2 3 4, scale = x, } } }",
    )]);
    assert_eq!(names(&loaded), ["Ok"]);
    let ok = model(&loaded, "Ok").unwrap();
    assert_eq!(
        (ok.attachments[0].offset, ok.attachments[0].scale),
        ([1.0, 2.0, 3.0], 1.0)
    );
    assert_eq!(loaded.models.problems.len(), 7);
}

#[test]
fn attachments_keep_the_order_of_first_appearance_and_merge_by_id() {
    let loaded = load(&[(
        "a.txt",
        "module Base { model Two { attachment B { bone = b1, } attachment A { bone = a1, } \
         attachment B { offset = 1 1 1, } } }",
    )]);
    let m = model(&loaded, "Two").unwrap();
    let ids: Vec<_> = m.attachments.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["B", "A"]);
    assert_eq!(
        (m.attachments[0].bone.as_deref(), m.attachments[0].offset),
        (Some("b1"), [1.0; 3])
    );
}

#[test]
fn a_model_defined_again_resets_its_plain_settings_keeps_attachments_and_loses_its_name() {
    let texts: Vec<(ScriptFile, String)> = vec![
        (
            file("pz-vanilla", "a/first.txt"),
            "module Base { model Dup { mesh = One, texture = TexOne, static = false, attachment A { bone = a, offset = 1 1 1, } } }".to_owned(),
        ),
        (
            file("pz-vanilla", "b/Second.txt"),
            "module Base { model Dup { mesh = Two, attachment A { offset = 2 2 2, } attachment B { } } }".to_owned(),
        ),
    ];
    let loaded = crate::load_script_texts(&texts);
    let m = model(&loaded, "Dup").unwrap();
    assert_eq!(
        (m.mesh.as_deref(), m.texture_name(), m.is_static),
        (Some("Two"), Some("Two"), true)
    );
    assert_eq!(m.attachments.len(), 2);
    assert_eq!(
        (m.attachments[0].bone.as_deref(), m.attachments[0].offset),
        (Some("a"), [2.0; 3])
    );
    assert!(m.has_lost_name());
    assert_eq!(m.full_type(), "Base.null");
    assert_eq!(m.identity.full_name(), "Base.Dup");
    assert_eq!(m.file_name(), "media/scripts/b/second.txt");
    assert_eq!(m.identity.loaded_body_count(), 4);
}

#[test]
fn disabled_models_are_not_listed() {
    let loaded = load(&[(
        "a.txt",
        "module Base { model Off { Enabled = false, } model DebugOnly { DebugOnly = true, } model On { } }",
    )]);
    assert_eq!(names(&loaded), ["On"]);
}

#[test]
fn the_kind_word_is_removed_from_the_name() {
    let loaded = load(&[("a.txt", "module Base { model Zzmodelz { } }")]);
    assert_eq!(names(&loaded), ["Zzz"]);
}

#[test]
fn garbage_scripts_do_not_panic() {
    for text in [
        "module Base { model",
        "module Base { model X { attachment { attachment { } } }",
        "module Base { model { mesh = } }",
        "module Base { model X { attachment A { offset = = , rotate = } scale = , } }",
    ] {
        let _ = load(&[("a.txt", text)]);
    }
}

#[test]
fn the_character_after_an_attachments_closing_brace_is_not_read() {
    // script-kinds S10 (experiment E29, model run): `},` loses its comma, so the next entry is lost with it.
    let loaded = load(&[(
        "a.txt",
        "module Base { model Lost { mesh = M, attachment A { offset = 1 1 1, }, texture = T, shader = S, } \
         model Kept { mesh = M, attachment A { offset = 1 1 1, }\ntexture = T,\nshader = S, } }",
    )]);
    let model = |name: &str| {
        loaded
            .models
            .models
            .iter()
            .find(|m| m.identity.name == name)
            .unwrap()
    };
    assert_eq!(model("Lost").texture_name(), Some("M"));
    assert_eq!(model("Lost").shader_name(), "S");
    assert_eq!(model("Kept").texture_name(), Some("T"));
}
