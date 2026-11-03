//! Behaviour tests of the item reader on invented scripts (spec `spec/data/item-scripts.md`; the cases mirror
//! the oracle experiments in `tests/oracle/item_scripts/`).

use super::*;
use crate::script::ScriptFile;

fn file(source: &str, path: &str) -> ScriptFile {
    ScriptFile {
        source_id: source.to_owned(),
        relative_path: path.to_owned(),
        path: path.into(),
    }
}

/// Loads invented files, all from the base game, in the order given.
fn load(files: &[(&str, &str)]) -> ItemLoad {
    let mut reader = ItemReader::default();
    for (path, text) in files {
        reader.read_file(&file("pz-vanilla", path), text);
    }
    reader.finish()
}

fn one(text: &str) -> ItemLoad {
    load(&[("t.txt", text)])
}

fn number(load: &ItemLoad, full_type: &str, key: &str) -> Option<f64> {
    match load.catalog.get(full_type)?.property_of_key(key)? {
        PropertyValue::Number(n) => Some(n),
        PropertyValue::Integer(i) => Some(f64::from(i)),
        other => panic!("{key} is not a number: {other:?}"),
    }
}

fn text(load: &ItemLoad, full_type: &str, key: &str) -> Option<String> {
    match load.catalog.get(full_type)?.property_of_key(key)? {
        PropertyValue::Text(t) => Some(t.into_owned()),
        other => panic!("{key} is not text: {other:?}"),
    }
}

#[test]
fn comment_inside_a_value_is_removed() {
    let l = one("module M { item A { Weight = /* c */ 3, Icon = X, /* after */ Tooltip = T, } }");
    assert_eq!(number(&l, "M.A", "Weight"), Some(3.0));
    assert_eq!(text(&l, "M.A", "Tooltip").as_deref(), Some("T"));
}

#[test]
fn double_slash_is_not_a_comment_and_swallows_the_next_entry() {
    let l = one("module M { item A {\n Weight = 2, // note\n Icon = X2,\n } }");
    assert_eq!(number(&l, "M.A", "Weight"), Some(2.0));
    assert_eq!(text(&l, "M.A", "Icon").as_deref(), Some("None"));
}

#[test]
fn missing_comma_merges_entries_and_removes_the_item() {
    let l = one("module M { item A {\n Weight = 4\n Icon = Y4,\n } item B { } }");
    assert!(l.catalog.get("M.A").is_none());
    assert!(l.catalog.get("M.B").is_some());
    assert!(
        matches!(&l.problems[0], LoadProblem::ItemRemoved { full_type, .. } if full_type == "M.A")
    );
}

#[test]
fn keys_are_case_insensitive_and_the_last_repeat_wins() {
    let l = one("module M { item A { weight = 7, WEIGHT = 80, ICON = q7, } }");
    assert_eq!(number(&l, "M.A", "Weight"), Some(80.0));
    assert_eq!(text(&l, "M.A", "icon").as_deref(), Some("q7"));
}

#[test]
fn quotes_and_inner_whitespace_are_kept_literally() {
    let l = one("module M { item A { Tooltip = \"Quoted text\", Icon =    Spaced Out   , } }");
    assert_eq!(
        text(&l, "M.A", "Tooltip").as_deref(),
        Some("\"Quoted text\"")
    );
    assert_eq!(text(&l, "M.A", "Icon").as_deref(), Some("Spaced Out"));
}

#[test]
fn a_second_equals_ends_the_value() {
    let l = one("module M { item A { Tooltip = a=b, } }");
    assert_eq!(text(&l, "M.A", "Tooltip").as_deref(), Some("a"));
}

#[test]
fn an_entry_without_a_value_removes_the_item_whatever_its_key() {
    let l = one(
        "module M { item A { Tooltip, } item B { Mystery, } item C { Tooltip=, } item D { Foo==, } \
         item E { FooBar = 1, =x, Tooltip==x, Icon = J, } }",
    );
    for gone in ["M.A", "M.B", "M.C", "M.D"] {
        assert!(l.catalog.get(gone).is_none(), "{gone}");
    }
    assert_eq!(text(&l, "M.E", "Icon").as_deref(), Some("J"));
    assert_eq!(text(&l, "M.E", "Tooltip").as_deref(), Some(""));
}

#[test]
fn text_after_the_last_comma_is_dropped() {
    let l = one("module M { item A { Weight = 6, Icon = L6 } }");
    assert_eq!(number(&l, "M.A", "Weight"), Some(6.0));
    assert_eq!(text(&l, "M.A", "Icon").as_deref(), Some("None"));
}

#[test]
fn empty_icon_removes_the_item_but_empty_tooltip_is_empty_text() {
    let l = one("module M { item A { Icon = , } item B { Tooltip = , } }");
    assert!(l.catalog.get("M.A").is_none());
    assert_eq!(text(&l, "M.B", "Tooltip").as_deref(), Some(""));
}

#[test]
fn repeated_definitions_merge_by_key_rule() {
    let l = one(
        "module T { item L1 { Tags = base:hasmetal;base:cutplant, EvolvedRecipe = Soup:3;Stew:3, \
         IconsForTexture = a;b, Weight = 1, } \
         item L1 { Tags = base:sharpenable;HasMetal, EvolvedRecipe = Salad:5, IconsForTexture = c, Weight = 2, } }",
    );
    let item = l.catalog.get("T.L1").unwrap();
    let tags: Vec<&str> = match item.property_of_key("Tags") {
        Some(PropertyValue::IdentifierSet(set)) => set.iter().map(String::as_str).collect(),
        other => panic!("{other:?}"),
    };
    assert_eq!(tags, ["base:hasmetal", "base:cutplant", "base:sharpenable"]);
    assert_eq!(
        item.property_of_key("EvolvedRecipe"),
        Some(PropertyValue::List(&[
            "Soup:3".into(),
            "Stew:3".into(),
            "Salad:5".into()
        ]))
    );
    assert_eq!(
        item.property_of_key("IconsForTexture"),
        Some(PropertyValue::List(&["c".into()]))
    );
    assert_eq!(number(&l, "T.L1", "Weight"), Some(2.0));
    assert_eq!(item.definition_count(), 2);
}

#[test]
fn a_bad_value_in_any_definition_removes_every_definition() {
    let l = one(
        "module T { item U5 { Weight = 4, } item U5 { Weight = abc, Tooltip = x, } item U5 { Weight = 5, } }",
    );
    assert!(l.catalog.get("T.U5").is_none());
    assert_eq!(l.problems.len(), 1);
}

#[test]
fn unknown_item_type_is_ignored() {
    let l = one(
        "module T { item U2 { ItemType = base:zzz, Tooltip = Tip2, } item F { ItemType = Food, } }",
    );
    assert_eq!(
        l.catalog.get("T.U2").unwrap().property_of_key("ItemType"),
        None
    );
    assert_eq!(
        l.catalog.get("T.F").unwrap().property_of_key("ItemType"),
        Some(PropertyValue::Identifier("base:food"))
    );
}

#[test]
fn unterminated_file_drops_its_items_and_every_later_file() {
    let mut reader = ItemReader::default();
    reader.read_file(
        &file("modA", "a.txt"),
        "module T { item Q1 { Weight = 61, } item Q2 {",
    );
    reader.read_file(&file("modA", "b.txt"), "module T { item Y1 { } }");
    reader.read_file(&file("modB", "c.txt"), "module T { item Z1 { } }");
    let l = reader.finish();
    assert!(l.catalog.get("T.Q1").is_none() && l.catalog.get("T.Y1").is_none());
    assert!(l.catalog.get("T.Z1").is_none());
    assert!(
        matches!(&l.problems[0], LoadProblem::UnterminatedFile { source_id, .. } if source_id == "modA")
    );
}

#[test]
fn header_word_is_lowercase_only_and_names_are_literal() {
    let l = one(
        "module T { Item H1 { } ITEM H2 { } item    H3   { } item H8 extra, { } item\nH4 { } \
             item Zitemz { } item SomeItem { } }",
    );
    let names: Vec<String> = l.catalog.all().iter().map(ItemScript::full_type).collect();
    assert_eq!(names, ["T.H3", "T.H8 extra,", "T.Zz", "T.SomeItem"]);
}

#[test]
fn text_or_comma_before_a_header_at_module_level_spoils_it() {
    let l = one("module T { Foo = bar, item U1 { }, item U2 { } weird Z { } item U3 { } }");
    let names: Vec<String> = l.catalog.all().iter().map(ItemScript::full_type).collect();
    assert_eq!(names, ["T.U3"]);
}

#[test]
fn byte_order_mark_spoils_the_first_module() {
    let l = load(&[
        ("a.txt", "\u{feff}module T { item A { } }"),
        ("b.txt", "module T { item B { } }"),
    ]);
    assert!(l.catalog.get("T.A").is_none() && l.catalog.get("T.B").is_some());
}

#[test]
fn nested_non_component_block_is_skipped_but_entries_around_it_apply() {
    let l = one("module T { item P1 { Weight = 51, { Icon = nested, } Tooltip = after, } }");
    assert_eq!(text(&l, "T.P1", "Icon").as_deref(), Some("None"));
    assert_eq!(text(&l, "T.P1", "Tooltip").as_deref(), Some("after"));
}

#[test]
fn components_merge_key_by_key_across_definitions() {
    let l = one(
        "module T { item X4 { component FluidContainer { Capacity = 2.0, ContainerName = One, } } \
         item X4 { component FluidContainer { Capacity = 3.0, } } }",
    );
    let item = l.catalog.get("T.X4").unwrap();
    assert_eq!(item.components().len(), 1);
    let settings = item.components()[0].fluid_container_settings();
    assert_eq!(
        (settings.capacity, settings.container_name.as_str()),
        (3.0, "One")
    );
}

#[test]
fn absent_keys_show_their_defaults_and_scales_apply() {
    let l = one("module T { item E { } item C { ColorRed = 128, } }");
    assert_eq!(number(&l, "T.E", "Weight"), Some(1.0));
    assert_eq!(number(&l, "T.E", "ColorRed"), Some(1.0));
    assert_eq!(
        number(&l, "T.C", "ColorRed"),
        Some(f64::from(128f32 / 255f32))
    );
    assert_eq!(text(&l, "T.E", "Tooltip"), None);
}

#[test]
fn model_names_are_resolved_against_model_blocks() {
    let l = one(
        "module T { model Foo { } item A { WorldStaticModel = Foo, StaticModel = Other.Bar, } \
         item B { WorldStaticModel = Nowhere, StaticModel = , } }",
    );
    assert_eq!(
        text(&l, "T.A", "WorldStaticModel").as_deref(),
        Some("T.Foo")
    );
    assert_eq!(text(&l, "T.A", "StaticModel").as_deref(), Some("Other.Bar"));
    assert_eq!(
        text(&l, "T.B", "WorldStaticModel").as_deref(),
        Some("???.Nowhere")
    );
    assert_eq!(text(&l, "T.B", "StaticModel"), None);
}

#[test]
fn unqualified_lookup_finds_the_base_module_only() {
    let l = one("module Base { item Axe { } } module Other { item Saw { } }");
    assert!(l.catalog.get("Axe").is_some());
    assert!(l.catalog.get("Saw").is_none());
    assert!(l.catalog.get("base.Axe").is_none());
}

#[test]
fn last_definition_decides_file_and_source() {
    let mut reader = ItemReader::default();
    reader.read_file(
        &file("pz-vanilla", "w.txt"),
        "module Base { item Axe { Weight = 3, Icon = A, } }",
    );
    reader.read_file(
        &file("mymod", "m.txt"),
        "module Base { item Axe { Weight = 9, } }",
    );
    let l = reader.finish();
    let axe = l.catalog.get("Base.Axe").unwrap();
    assert_eq!(
        (axe.source_id(), axe.file_name()),
        ("mymod", "media/scripts/m.txt")
    );
    assert_eq!(number(&l, "Base.Axe", "Weight"), Some(9.0));
    assert_eq!(text(&l, "Base.Axe", "Icon").as_deref(), Some("A"));
}

mod derived;
mod robustness;
