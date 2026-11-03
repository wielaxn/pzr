//! Derived values, registration and components on invented scripts (spec item-derived-properties.md).

use super::{file, number, one};
use crate::hashing::registry_ids;
use crate::items::tables::ItemNameTable;
use crate::items::{ComponentKind, ItemReader};

#[test]
fn obsolete_disabled_and_debug_only_items_are_absent_but_keep_their_registry_id() {
    let l = one(
        "module T { item A { Obsolete = true, } item B { Enabled = false, } item C { DebugOnly = TRUE, } \
         item D { Weight = x, } item E { } }",
    );
    assert_eq!(l.catalog.len(), 1);
    let expected = registry_ids(&["T.A", "T.B", "T.C", "T.D", "T.E"])[4];
    assert_eq!(l.catalog.get("T.E").unwrap().registry_id(), expected);
}

#[test]
fn capacity_is_limited_by_the_weight_applied_before_it() {
    let l = one(
        "module T { item A { Weight = 60, Capacity = 5, } item B { Capacity = 5, Weight = 60, } }",
    );
    assert_eq!(l.catalog.get("T.A").unwrap().capacity(), -10);
    assert_eq!(l.catalog.get("T.B").unwrap().capacity(), 5);
}

#[test]
fn null_impact_sound_and_blank_drop_sound_give_no_value() {
    let l = one("module T { item A { ImpactSound = null, DropSound = Thud, DropSound = , } }");
    let item = l.catalog.get("T.A").unwrap();
    assert_eq!(item.property_of_key("ImpactSound"), None);
    assert_eq!(item.property_of_key("DropSound"), None);
}

#[test]
fn components_appear_in_entry_order_and_attributes_come_from_keys() {
    let l = one(
        "module T { item A { component Durability { MaxHitPoints = 3, } Sharpness = 1, HeadCondition = 2, \
         component FluidContainer { Capacity = 0.01, ContainerName = a b, Fluids { fluid = W:1, fluid = X:2, } } \
         component fluidcontainer { } component NoSuch { } } }",
    );
    let item = l.catalog.get("T.A").unwrap();
    let kinds: Vec<ComponentKind> = item.components().iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        [
            ComponentKind::Durability,
            ComponentKind::Attributes,
            ComponentKind::FluidContainer
        ]
    );
    let names = item.components()[1].attribute_names_in_listed_order();
    assert_eq!(names.len(), 3);
    assert!(names.contains(&"TimesHeadRepaired"));
    let fluid = item.components()[2].fluid_container_settings();
    assert_eq!(f64::from(fluid.capacity), 0.05000000074505806);
    assert_eq!(
        (fluid.container_name.as_str(), fluid.initial_fluid_count),
        ("ab", 2)
    );
}

#[test]
fn bad_fluid_number_removes_the_item() {
    let l = one("module T { item A { component FluidContainer { Capacity = abc, } } }");
    assert!(l.catalog.is_empty());
}

#[test]
fn script_version_changes_with_every_definition_and_its_source() {
    let mut reader = ItemReader::default();
    reader.read_file(
        &file("pz-vanilla", "a.txt"),
        "module T { item A { Weight = 1, } item B { Weight = 1, } }",
    );
    reader.read_file(
        &file("modX", "b.txt"),
        "module T { item B { Weight = 1, } }",
    );
    let l = reader.finish();
    let a = l.catalog.get("T.A").unwrap();
    let b = l.catalog.get("T.B").unwrap();
    assert_eq!(b.bodies().len(), 2);
    assert_eq!(
        b.bodies()[1],
        ("modX".to_owned(), "item B { Weight = 1, }".to_owned())
    );
    assert_ne!(a.script_version(), b.script_version());
}

#[test]
fn display_name_falls_back_to_the_key_then_the_full_type() {
    let l = one("module T { item A { DisplayName = Nice, } item B { DisplayName = , } }");
    let table = ItemNameTable::from_json("{}");
    let shown = |t: &str| {
        let item = l.catalog.get(t).unwrap();
        table.display_name(&item.full_type(), item.display_name_key())
    };
    assert_eq!(
        (shown("T.A").as_str(), shown("T.B").as_str()),
        ("Nice", "T.B")
    );
}

#[test]
fn accumulating_keys_append_across_definitions() {
    let l = one(
        "module T { item A { Palettes = P1/P2, ResearchableRecipes = R1, SoundParameter = Foo 1, } \
         item A { Palettes = P3, ResearchableRecipes = R2;R1, SoundParameter = Foo 3, VehiclePartModel = a b c, } }",
    );
    let item = l.catalog.get("T.A").unwrap();
    assert_eq!(item.palette_choices(), ["P1", "P2", "P3"]);
    assert_eq!(item.researchable_recipes_from_keys(), ["R1", "R2"]);
    assert_eq!(item.sound_parameter("Foo"), Some("3"));
    assert_eq!(item.sound_parameter("foo"), None);
    assert_eq!(item.vehicle_part_model_count(), Some(1));
    assert_eq!(number(&l, "T.A", "Weight"), Some(1.0));
}

#[test]
fn durability_materials_are_checked_exactly() {
    let l = one(
        "module T { item W { component Durability { Material = Wood_Solid, } } \
         item L { component Durability { Material = wood_solid, } } item S { component Durability { Material = Snow, } } }",
    );
    assert!(l.catalog.get("T.W").is_some() && l.catalog.get("T.S").is_some());
    assert!(l.catalog.get("T.L").is_none());
}

#[test]
fn container_filters_add_up_across_blocks_and_definitions() {
    let l = one(
        "module T { item Box { component FluidContainer { whitelist { fluids { Water, Beer, } categories { Fuel, } } \
         blacklist { fluid = Bleach/Acid, } } } item Box { component FluidContainer { whitelist { fluids { Wine, } } } } }",
    );
    let container = &l.catalog.get("T.Box").unwrap().components()[0];
    let white = container.whitelist.as_ref().unwrap();
    assert_eq!(white.fluids, ["Water", "Beer", "Wine"]);
    assert_eq!(white.categories.len(), 1);
    assert_eq!(
        container.blacklist.as_ref().unwrap().fluids,
        ["Bleach", "Acid"]
    );
}

#[test]
fn unregistered_tags_add_no_tag() {
    let l = one("module T { item A { Tags = HasMetal;ZzNotATag, } }");
    let item = l.catalog.get("T.A").unwrap();
    assert!(item.has_tag("base:hasmetal") && !item.has_tag("base:zznotatag"));
}
