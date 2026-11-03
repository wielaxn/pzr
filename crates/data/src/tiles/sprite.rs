//! A sprite and how one tile's pairs become its object type, properties and flags (spec tile-definitions.md P1 to
//! P10).

use std::collections::{BTreeMap, BTreeSet};

use super::names::{flag, flag_index, object_type, object_type_index};
use super::registry::ValueRegistry;

/// Where a sprite sits in a sprite grid (M7, M8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridPlace {
    pub width: i32,
    pub height: i32,
    pub levels: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub index: i32,
    pub count: i32,
    pub anchor: String,
}

/// One sprite of the sprite name table.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sprite {
    /// `getName()`; `None` for a sprite added by a lookup (L4, L5).
    pub name: Option<String>,
    pub id: i32,
    /// Index into the object type names; `None` is `MAX` (no type).
    pub object_type: Option<usize>,
    /// Stored properties, sorted by character code (G2).
    pub properties: BTreeMap<String, String>,
    /// Flag indices (G2: listed in index order).
    pub flags: BTreeSet<usize>,
    /// P8.
    pub parent_name: Option<String>,
    /// M7, M8.
    pub grid: Option<GridPlace>,
}

/// P6: the sprite whose `tree` value is stored as `1`, and the tileset prefix that makes every tree size 4.
const TREE_EXCEPTION_SPRITE: &str = "e_riverbirch_1_1";
const VEGETATION_TREES_PREFIX: &str = "vegetation_trees";
const TREE_SIZE_RANGE: std::ops::RangeInclusive<i32> = 1..=4;
const DEFAULT_TREE_SIZE: i32 = 4;
const SMALL_TREE_LARGEST: i32 = 2;
/// P9: name parts that give a sprite the flag `attachedFloor` before its pairs.
const ATTACHED_FLOOR_NAME_PARTS: [&str; 2] = ["damaged", "trash_"];
/// P10.
const LIGHT_KEYS: [&str; 3] = ["lightR", "lightG", "lightB"];

/// P5: extra flags (and whether the key makes a wall and stores itself as empty text) of keys that add more.
const KEY_EXTRAS: [(&str, &[&str], bool); 18] = [
    (
        "HoppableN",
        &["collideN", "canPathN", "transparentN"],
        false,
    ),
    (
        "HoppableW",
        &["collideW", "canPathW", "transparentW"],
        false,
    ),
    ("WallN", &["collideN", "cutN"], true),
    ("WallNTrans", &["collideN", "cutN", "transparentN"], true),
    ("WallW", &["collideW", "cutW"], true),
    ("WallWTrans", &["collideW", "transparentW", "cutW"], true),
    ("WallNW", &["collideN", "cutN", "collideW", "cutW"], true),
    (
        "WallNWTrans",
        &[
            "collideN",
            "cutN",
            "collideW",
            "transparentN",
            "transparentW",
            "cutW",
        ],
        true,
    ),
    ("DoorWallN", &["cutN"], false),
    ("DoorWallNTrans", &["cutN", "transparentN"], false),
    ("DoorWallW", &["cutW"], false),
    ("DoorWallWTrans", &["cutW", "transparentW"], false),
    ("cutN", &["cutN"], false),
    ("cutW", &["cutW"], false),
    ("CantClimb", &["CantClimb"], false),
    ("NoWallLighting", &["NoWallLighting"], false),
    ("ForceAmbient", &["ForceAmbient"], false),
    ("WallSE", &["cutW", "WallSE"], false),
];
/// P5: keys of the list above whose `+prop` store happens without a wall (door walls).
const DOOR_WALL_KEYS: [&str; 4] = ["DoorWallN", "DoorWallNTrans", "DoorWallW", "DoorWallWTrans"];
/// P5: unbreakable windows: their flags, all of which also make a wall.
const UNBREAKABLE_WINDOWS: [(&str, &[&str]); 3] = [
    (
        "UnbreakableWindowW",
        &["canPathW", "collideW", "cutW", "transparentW"],
    ),
    (
        "UnbreakableWindowN",
        &["canPathN", "collideN", "cutN", "transparentN"],
    ),
    (
        "UnbreakableWindowNW",
        &["cutN", "transparentN", "collideN", "collideW", "cutW"],
    ),
];

impl Sprite {
    /// A fresh sprite of a tile (P9 applied).
    pub fn for_tile(name: &str, id: i32) -> Sprite {
        let mut sprite = Sprite {
            name: Some(name.to_owned()),
            id,
            ..Sprite::default()
        };
        if ATTACHED_FLOOR_NAME_PARTS
            .iter()
            .any(|part| name.contains(part))
        {
            sprite.flags.insert(flag("attachedFloor"));
        }
        sprite
    }

    pub fn has_flag(&self, name: &str) -> bool {
        flag_index(name).is_some_and(|i| self.flags.contains(&i))
    }

    pub fn set_flag(&mut self, name: &str) {
        self.flags.insert(flag(name));
    }

    pub fn property(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(String::as_str)
    }

    /// P1: a flag name sets the flag; anything else is stored (V5).
    pub fn set(&mut self, registry: &ValueRegistry, key: &str, value: &str) {
        match flag_index(key) {
            Some(index) => {
                self.flags.insert(index);
            }
            None => self.set_without_flag_check(registry, key, value),
        }
    }

    /// Stores a property whatever its key (V5; nothing for an unregistered key, V2).
    pub fn set_without_flag_check(&mut self, registry: &ValueRegistry, key: &str, value: &str) {
        if let Some(stored) = registry.stored(key, value) {
            self.properties.insert(key.to_owned(), stored);
        }
    }

    /// All pairs of a tile, then P10.
    pub fn apply_pairs(
        &mut self,
        registry: &ValueRegistry,
        tileset: &str,
        pairs: &[(String, String)],
    ) {
        for (key, value) in pairs {
            self.apply_pair(registry, tileset, key, value);
        }
        if LIGHT_KEYS.iter().any(|k| self.properties.contains_key(*k)) {
            for key in LIGHT_KEYS {
                if !self.properties.contains_key(key) {
                    self.set(registry, key, "0");
                }
            }
        }
    }

    /// One pair: P2 to P8.
    fn apply_pair(&mut self, registry: &ValueRegistry, tileset: &str, key: &str, value: &str) {
        if let Some(index) = object_type_index(key) {
            return self.apply_object_type(registry, tileset, index, key, value);
        }
        match key {
            "firerequirement" | "fireRequirement" | "BurntTile" => return,
            "FloorHeight" => return self.apply_floor_height(value),
            _ => {}
        }
        self.set(registry, key, value);
        if key == "WindowN" || key == "WindowW" || key.eq_ignore_ascii_case("container") {
            self.set_without_flag_check(registry, key, value);
        }
        self.apply_key_extras(registry, key);
        if key == "interior" && value == "false" {
            self.set_flag("exterior");
        }
        if key == "name" {
            self.parent_name = Some(value.to_owned());
        }
    }

    /// P2, P6.
    fn apply_object_type(
        &mut self,
        registry: &ValueRegistry,
        tileset: &str,
        index: usize,
        key: &str,
        value: &str,
    ) {
        let is_door = self
            .object_type
            .is_some_and(|t| t == object_type("doorW") || t == object_type("doorN"));
        if key == "wall" && is_door {
            return;
        }
        self.object_type = Some(index);
        if key == "doorW" || key == "doorN" {
            self.set_flag(key);
        }
        if key == "tree" {
            self.apply_tree(registry, tileset, value);
        }
    }

    /// P6.
    fn apply_tree(&mut self, registry: &ValueRegistry, tileset: &str, value: &str) {
        let stored = if self.name.as_deref() == Some(TREE_EXCEPTION_SPRITE) {
            "1"
        } else {
            value
        };
        self.set(registry, "tree", stored);
        self.set_flag("blocksight");
        let size = if tileset.starts_with(VEGETATION_TREES_PREFIX) {
            DEFAULT_TREE_SIZE
        } else {
            value.parse().unwrap_or(DEFAULT_TREE_SIZE)
        };
        let size = size.clamp(*TREE_SIZE_RANGE.start(), *TREE_SIZE_RANGE.end());
        if size <= SMALL_TREE_LARGEST {
            self.flags.remove(&flag("blocksight"));
        }
        self.set(registry, "MaterialType", "Wood_Solid");
    }

    /// P3.
    fn apply_floor_height(&mut self, value: &str) {
        match value {
            "OneThird" => self.set_flag("FloorHeightOneThird"),
            "TwoThirds" => self.set_flag("FloorHeightTwoThirds"),
            _ => {}
        }
    }

    /// P5.
    fn apply_key_extras(&mut self, registry: &ValueRegistry, key: &str) {
        if let Some((_, flags, wall)) = KEY_EXTRAS.iter().find(|(k, _, _)| *k == key) {
            flags.iter().for_each(|f| self.set_flag(f));
            if *wall || DOOR_WALL_KEYS.contains(&key) {
                self.set_without_flag_check(registry, key, "");
            }
            if *wall {
                self.object_type = Some(object_type("wall"));
            }
        }
        self.apply_window_extras(registry, key);
    }

    /// P5: the window keys.
    fn apply_window_extras(&mut self, registry: &ValueRegistry, key: &str) {
        match key {
            "windowN" | "windowW" => {
                let side = &key[key.len() - 1..];
                let upper = format!("Window{side}");
                self.set(registry, &upper, &upper);
                self.set_without_flag_check(registry, &upper, &upper);
                self.set_flag(&format!("transparent{side}"));
            }
            "WindowW" | "WindowN" => {
                let side = &key[key.len() - 1..];
                for f in ["canPath", "collide", "cut", "transparent"] {
                    self.set_flag(&format!("{f}{side}"));
                }
                self.object_type = Some(object_type(&format!("windowF{side}")));
                self.flags.remove(&flag(&format!("Hoppable{side}")));
            }
            _ => {
                if let Some((_, flags)) = UNBREAKABLE_WINDOWS.iter().find(|(k, _)| *k == key) {
                    flags.iter().for_each(|f| self.set_flag(f));
                    self.object_type = Some(object_type("wall"));
                }
            }
        }
    }
}
