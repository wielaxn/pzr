//! Tile rules on invented tile files (spec tile-definitions.md; cases mirror experiment E20).

use super::file::tests::file_bytes;
use super::{EntitySprites, Sprite, SpriteTable, TileFileInput, load_sprite_table};

type Tile<'a> = &'a [(&'a str, &'a str)];

fn input(label: &str, number: Option<i32>, tilesets: &[(&str, i32, &[Tile<'_>])]) -> TileFileInput {
    TileFileInput {
        label: label.to_owned(),
        bytes: file_bytes(tilesets),
        number,
    }
}

fn table(files: &[TileFileInput]) -> SpriteTable {
    load_sprite_table(files, &[], &[])
}

fn sprite<'t>(t: &'t SpriteTable, name: &str) -> &'t Sprite {
    t.sprites
        .get(name)
        .unwrap_or_else(|| panic!("no sprite {name}"))
}

fn object_type(s: &Sprite) -> Option<&'static str> {
    s.object_type.map(|i| super::OBJECT_TYPES[i])
}

#[test]
fn ids_follow_the_file_and_tileset_numbers_and_replacement_keeps_them() {
    let t = table(&[
        input(
            "a",
            Some(1),
            &[("set_a", 3, &[&[("k", "1")], &[("k", "2")]])],
        ),
        input(
            "b",
            Some(4),
            &[("set_b", 2, &[&[]]), ("set_a", 9, &[&[("other", "x")]])],
        ),
    ]);
    assert_eq!(sprite(&t, "set_a_1").id, 2 * 1024 + 1);
    assert_eq!(sprite(&t, "set_b_0").id, 1_048_576 + 2 * 262_144 + 512);
    let replaced = sprite(&t, "set_a_0");
    assert_eq!(replaced.id, 2 * 1024);
    assert!(replaced.property("k").is_none() && replaced.property("other") == Some("x"));
    assert_eq!(sprite(&t, "set_a_1").property("k"), Some("2"));
}

#[test]
fn a_patch_adds_to_existing_sprites_only() {
    let t = table(&[
        input("a", Some(1), &[("set_a", 1, &[&[("k", "1")]])]),
        input(
            "p",
            None,
            &[
                ("set_a", 7, &[&[("added", "y")]]),
                ("none", 1, &[&[("k", "1")]]),
            ],
        ),
    ]);
    assert_eq!(sprite(&t, "set_a_0").property("added"), Some("y"));
    assert_eq!(sprite(&t, "set_a_0").property("k"), Some("1"));
    assert!(!t.sprites.contains_key("none_0"));
}

#[test]
fn flags_types_and_wall_keys() {
    let t = table(&[input(
        "a",
        Some(1),
        &[(
            "w",
            1,
            &[
                &[("solid", ""), ("WallN", ""), ("container", "crate")],
                &[("doorW", ""), ("wall", "")],
                &[("HoppableW", ""), ("WindowW", "")],
                &[
                    ("FloorHeight", "OneThird"),
                    ("BurntTile", "x"),
                    ("interior", "false"),
                ],
            ],
        )],
    )]);
    let wall = sprite(&t, "w_0");
    assert!(wall.has_flag("solid") && wall.has_flag("collideN") && wall.has_flag("container"));
    assert_eq!(
        (
            object_type(wall),
            wall.property("WallN"),
            wall.property("container")
        ),
        (Some("wall"), Some(""), Some("crate"))
    );
    assert_eq!(object_type(sprite(&t, "w_1")), Some("doorW"));
    let window = sprite(&t, "w_2");
    assert!(
        !window.has_flag("HoppableW")
            && window.has_flag("WindowW")
            && window.property("WindowW").is_some()
    );
    assert_eq!(object_type(window), Some("windowFW"));
    let floor = sprite(&t, "w_3");
    assert!(floor.has_flag("FloorHeightOneThird") && floor.has_flag("exterior"));
    assert!(floor.property("BurntTile").is_none() && floor.property("FloorHeight").is_none());
}

#[test]
fn trees_get_sizes_and_material() {
    let t = table(&[input(
        "a",
        Some(1),
        &[
            (
                "trees",
                1,
                &[
                    &[("tree", "9")],
                    &[("tree", "1")],
                    &[("MaterialType", "Stone")],
                    &[("MaterialType", "Wood_Solid")],
                ],
            ),
            ("vegetation_trees_x", 2, &[&[("tree", "1")]]),
        ],
    )]);
    assert!(sprite(&t, "trees_0").has_flag("blocksight"));
    assert!(!sprite(&t, "trees_1").has_flag("blocksight"));
    assert!(sprite(&t, "vegetation_trees_x_0").has_flag("blocksight"));
    assert_eq!(
        sprite(&t, "trees_0").property("MaterialType"),
        Some("Wood_Solid")
    );
}

#[test]
fn doors_open_their_sprite_two_further_on() {
    let t = table(&[input(
        "a",
        Some(1),
        &[(
            "d",
            1,
            &[
                &[("doorN", "")],
                &[],
                &[],
                &[("doorW", ""), ("DoubleDoor", "5")],
            ],
        )],
    )]);
    let open = sprite(&t, "d_2");
    assert!(open.has_flag("open") && open.has_flag("doorN"));
    assert_eq!(object_type(open), Some("doorN"));
    assert!(sprite(&t, "d_3").has_flag("open"));
}

#[test]
fn moveable_groups_get_offsets_and_grids_get_anchors() {
    let member = |facing: &'static str| -> Vec<(&'static str, &'static str)> {
        vec![
            ("IsMoveAble", ""),
            ("CustomName", "Chair"),
            ("GroupName", "Red"),
            ("Facing", facing),
        ]
    };
    let (n, e) = (member("N"), member("E"));
    let grid = |pos: &'static str| -> Vec<(&'static str, &'static str)> {
        vec![
            ("IsMoveAble", ""),
            ("CustomName", "Bed"),
            ("GroupName", "Big"),
            ("Facing", "S"),
            ("SpriteGridPos", pos),
        ]
    };
    let (g0, g1) = (grid("0,0"), grid("1,0,1"));
    let t = table(&[input("a", Some(1), &[("m", 1, &[&n, &[], &e, &g0, &g1])])]);
    assert_eq!(sprite(&t, "m_0").property("Eoffset"), Some("2"));
    assert_eq!(sprite(&t, "m_2").property("Noffset"), Some("-2"));
    let place = sprite(&t, "m_4").grid.clone().unwrap();
    assert_eq!(
        (
            place.width,
            place.height,
            place.levels,
            place.index,
            place.count
        ),
        (2, 1, 2, 3, 4)
    );
    assert_eq!(place.anchor, "m_3");
}

#[test]
fn entity_sprites_and_start_up_extras() {
    let files = [input(
        "a",
        Some(1),
        &[("fixtures_railings_01", 1, &[&[("HasLightOnSprite", "")]])],
    )];
    let entities = [EntitySprites {
        entity: "Ent".into(),
        sprites: vec!["fixtures_railings_01_0".into()],
    }];
    let t = load_sprite_table(&files, &[], &entities);
    let s = sprite(&t, "fixtures_railings_01_0");
    assert!(
        s.has_flag("NeverCutaway") && s.has_flag("EntityScript") && !s.has_flag("HasLightOnSprite")
    );
    assert_eq!(s.property("EntityScriptName"), Some("Ent"));
    assert!(t.sprites[""].has_flag("invisible"));
    assert_eq!(t.sprites["media/ui/missing-tile.png"].name, None);
    assert_eq!(sprite(&t, "jumbo_tree_01_0").id, 1_841_152);
}
