//! The value registry: which values each property key can hold (spec tile-definitions.md V1 to V5).

use std::collections::HashMap;

use super::file::TilesetRecord;

/// V3: keys that get their own name as a value.
const KEYS_GIVEN_THEIR_NAME: [&str; 5] = ["WindowN", "WindowW", "DoorWallN", "DoorWallW", "WallSE"];
/// V3: offset keys and their exact value range.
const OFFSET_KEYS: [&str; 4] = ["Noffset", "Soffset", "Woffset", "Eoffset"];
const OFFSET_RANGE: std::ops::RangeInclusive<i32> = -96..=96;
/// V3: tree sizes appended to `tree`, the light keys and the value they get, and the surface keys and range.
const TREE_KEY: &str = "tree";
const EXTRA_TREE_VALUES: [&str; 4] = ["5", "6", "7", "8"];
const LIGHT_KEYS: [&str; 3] = ["lightR", "lightG", "lightB"];
const SURFACE_KEYS: [&str; 2] = ["ItemHeight", "Surface"];
const SURFACE_RANGE: std::ops::RangeInclusive<i32> = 0..=96;
/// V3: the key holding entity script names.
pub const ENTITY_SCRIPT_KEY: &str = "EntityScriptName";

/// Every registered key with its values in the order first seen.
#[derive(Debug, Clone, Default)]
pub struct ValueRegistry {
    values: HashMap<String, Vec<String>>,
}

impl ValueRegistry {
    /// V1: the keys and values of every file, in file order.
    pub fn note_tilesets(&mut self, tilesets: &[TilesetRecord]) {
        for (key, value) in tilesets.iter().flat_map(|t| t.tiles.iter().flatten()) {
            self.add(key, value);
        }
    }

    fn add(&mut self, key: &str, value: &str) {
        let values = self.values.entry(key.to_owned()).or_default();
        if !values.iter().any(|v| v == value) {
            values.push(value.to_owned());
        }
    }

    /// V3: the values the game adds after reading, then the entity script names.
    pub fn add_fixed_values(&mut self, entity_names: &[String]) {
        for key in KEYS_GIVEN_THEIR_NAME {
            self.add(key, key);
        }
        for key in OFFSET_KEYS {
            self.values.insert(
                key.to_owned(),
                OFFSET_RANGE.map(|v| v.to_string()).collect(),
            );
        }
        EXTRA_TREE_VALUES.iter().for_each(|v| self.add(TREE_KEY, v));
        LIGHT_KEYS.iter().for_each(|k| self.add(k, "0"));
        for key in SURFACE_KEYS {
            SURFACE_RANGE.for_each(|v| self.add(key, &v.to_string()));
        }
        self.values.entry(ENTITY_SCRIPT_KEY.to_owned()).or_default();
        entity_names
            .iter()
            .for_each(|name| self.add(ENTITY_SCRIPT_KEY, name));
    }

    /// V5: what a property set to `value` reads back as: the value when registered for the key, else the key's
    /// first value, else empty text; `None` when the key is not registered at all (V2: nothing is stored).
    pub fn stored(&self, key: &str, value: &str) -> Option<String> {
        let values = self.values.get(key)?;
        Some(match values.iter().find(|v| *v == value) {
            Some(found) => found.clone(),
            None => values.first().cloned().unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> ValueRegistry {
        let tiles = vec![
            vec![("BedType".to_owned(), "badBed".to_owned())],
            vec![("BedType".to_owned(), "good".to_owned())],
        ];
        let mut registry = ValueRegistry::default();
        registry.note_tilesets(&[TilesetRecord {
            name: "t".into(),
            image: String::new(),
            width: 2,
            height: 1,
            number: 1,
            tiles,
        }]);
        registry.add_fixed_values(&["Ent".to_owned()]);
        registry
    }

    #[test]
    fn unregistered_values_read_as_the_first_and_unknown_keys_store_nothing() {
        let r = registry();
        assert_eq!(r.stored("BedType", "good").as_deref(), Some("good"));
        assert_eq!(r.stored("BedType", "other").as_deref(), Some("badBed"));
        assert_eq!(r.stored("Noffset", "120").as_deref(), Some("-96"));
        assert_eq!(r.stored("Noffset", "5").as_deref(), Some("5"));
        assert_eq!(r.stored("NoSuchKey", "x"), None);
        assert_eq!(r.stored(ENTITY_SCRIPT_KEY, "Ent").as_deref(), Some("Ent"));
    }
}
