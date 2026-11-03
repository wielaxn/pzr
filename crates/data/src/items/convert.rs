//! Turning one entry of an item definition into a typed value (spec: data.items.parse.001).

use super::evolved_entry::parse_evolved_recipe_entry;
use super::keys::{ItemKey, KeyKind};
use super::values::{
    normalise_identifier, read_boolean, read_identifier_set, read_integer, read_list, read_number,
};

/// The key whose negative values are raised to 0 (rule I5, experiment E2 B07).
const KEY_CLAMPED_AT_ZERO: &str = "weight";

/// Keys capped at 100 (rule I5, E12 X01).
const KEYS_CAPPED_AT_HUNDRED: [&str; 3] = ["bitedefense", "bulletdefense", "scratchdefense"];
const DEFENSE_CAP: f32 = 100.0;

/// The item types registered in this build (rule I8), with their namespace.
pub const ITEM_TYPES: [&str; 16] = [
    "base:alarmclock",
    "base:alarmclockclothing",
    "base:animal",
    "base:clothing",
    "base:container",
    "base:drainable",
    "base:food",
    "base:key",
    "base:keyring",
    "base:literature",
    "base:map",
    "base:moveable",
    "base:normal",
    "base:radio",
    "base:weapon",
    "base:weaponpart",
];

/// Text keys that reject an empty value, removing the item (rule I1, experiment E10 U1).
const TEXT_KEYS_REQUIRING_A_VALUE: [&str; 1] = ["icon"];

/// Text keys for which the exact lowercase text `null` means "no value" (rule I1).
const KEYS_WHERE_NULL_MEANS_NONE: [&str; 2] = ["impactsound", "hitsound"];
const NULL_TEXT: &str = "null";

/// Text keys for which an empty or blank value means "no value" and clears an earlier one (rule I1).
const KEYS_WHERE_BLANK_MEANS_NONE: [&str; 25] = [
    "dropsound",
    "opensound",
    "closesound",
    "putinsound",
    "placeonesound",
    "placemultiplesound",
    "equipsound",
    "unequipsound",
    "insertammostartsound",
    "insertammosound",
    "insertammostopsound",
    "ejectammostartsound",
    "ejectammosound",
    "ejectammostopsound",
    "bringtobearsound",
    "aimreleasesound",
    "fillfromdispensersound",
    "fillfromlakesound",
    "fillfromtapsound",
    "fillfromtoiletsound",
    "bullethitarmoursound",
    "weaponhitarmoursound",
    "physicsobject",
    "onlyacceptcategory",
    "acceptitemfunction",
];

/// The list key whose elements must each read as a recipe key with an amount (evolved-recipes.md L2).
const EVOLVED_RECIPE_KEY: &str = "evolvedrecipe";

/// Separator of palette names (rule M5a).
const PALETTE_SEPARATOR: char = '/';
/// Separator of researchable recipe names (rule M5a).
const RECIPE_SEPARATOR: char = ';';
/// Words of a vehicle part model entry: part, part model, model (D20).
const VEHICLE_PART_MODEL_WORDS: usize = 3;

/// A converted entry value.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyValue {
    Text(String),
    Boolean(bool),
    Integer(i32),
    Number(f32),
    List(Vec<String>),
    /// A single namespaced identifier (the item type).
    Identifier(String),
    /// A set of namespaced identifiers in first-seen order.
    IdentifierSet(Vec<String>),
    /// Sound parameter names and values (D21).
    SoundParameters(Vec<(String, String)>),
    /// How many vehicle part models the entries added (D20); present once the key appears.
    VehiclePartModels(u32),
    /// Set to "no value" (rule I1 blank and `null` forms): the property is absent, not defaulted.
    NoValue,
}

/// What reading one entry's value gave.
#[derive(Debug, Clone, PartialEq)]
pub enum Conversion {
    /// The key takes this value (merged by the key's rule).
    Value(KeyValue),
    /// The entry is ignored and the key keeps what it had (an unknown item type, rule I8).
    Ignored,
    /// The entry names an attribute of the attributes component (C4).
    Attribute,
    /// The value has the wrong shape for its key: the item is removed (rule I11).
    Rejected,
}

/// Reads `value` (already trimmed) by the kind of `key`.
pub fn convert_entry(key: &ItemKey, value: &str) -> Conversion {
    if value.is_empty() && TEXT_KEYS_REQUIRING_A_VALUE.contains(&key.name) {
        return Conversion::Rejected;
    }
    match key.kind {
        KeyKind::Text => text(key, value),
        KeyKind::Boolean => Conversion::Value(KeyValue::Boolean(read_boolean(value))),
        KeyKind::Integer => accepted(read_integer(value).map(KeyValue::Integer)),
        KeyKind::Number => {
            accepted(read_number(value).map(|n| KeyValue::Number(clamp_number(key, n))))
        }
        KeyKind::List | KeyKind::AppendedList => accepted(
            read_list(value)
                .filter(|elements| elements_fit_key(key, elements))
                .map(owned_list),
        ),
        KeyKind::IdentifierSet => {
            accepted(read_identifier_set(value).map(|set| identifier_set(key, set)))
        }
        KeyKind::ItemType => item_type(value),
        KeyKind::UniqueAppendedList => Conversion::Value(names_split_at(value, RECIPE_SEPARATOR)),
        KeyKind::Palettes => Conversion::Value(names_split_at(value, PALETTE_SEPARATOR)),
        KeyKind::SoundParameter => sound_parameter(value),
        KeyKind::VehiclePartModel => Conversion::Value(vehicle_part_model(value)),
        KeyKind::Attribute => Conversion::Attribute,
    }
}

fn accepted(value: Option<KeyValue>) -> Conversion {
    value.map_or(Conversion::Rejected, Conversion::Value)
}

/// Evolved-recipes.md L2: an element with an amount that is not an integer removes the item.
fn elements_fit_key(key: &ItemKey, elements: &[&str]) -> bool {
    key.name != EVOLVED_RECIPE_KEY
        || elements
            .iter()
            .all(|element| parse_evolved_recipe_entry(element).is_some())
}

fn owned_list(elements: Vec<&str>) -> KeyValue {
    KeyValue::List(elements.into_iter().map(str::to_owned).collect())
}

/// Rule I1 with its per-key exceptions.
fn text(key: &ItemKey, value: &str) -> Conversion {
    let null_is_none = value == NULL_TEXT && KEYS_WHERE_NULL_MEANS_NONE.contains(&key.name);
    let blank_is_none = value.is_empty() && KEYS_WHERE_BLANK_MEANS_NONE.contains(&key.name);
    if null_is_none || blank_is_none {
        return Conversion::Value(KeyValue::NoValue);
    }
    Conversion::Value(KeyValue::Text(value.to_owned()))
}

/// The key whose identifiers must be registered item tags (I7).
const TAG_KEY: &str = "tags";

/// I7: an element of `Tags` that names no registered tag adds no tag.
fn identifier_set(key: &ItemKey, set: Vec<String>) -> KeyValue {
    if key.name != TAG_KEY {
        return KeyValue::IdentifierSet(set);
    }
    KeyValue::IdentifierSet(
        set.into_iter()
            .filter(|tag| super::tags::is_registered_tag(tag))
            .collect(),
    )
}

/// Rule I5: a negative weight becomes 0; the defense values are capped at 100.
fn clamp_number(key: &ItemKey, number: f32) -> f32 {
    if key.name == KEY_CLAMPED_AT_ZERO && number < 0.0 {
        0.0
    } else if KEYS_CAPPED_AT_HUNDRED.contains(&key.name) {
        number.min(DEFENSE_CAP)
    } else {
        number
    }
}

/// Rule I8: the type is namespaced like an identifier; an unregistered type is ignored.
fn item_type(value: &str) -> Conversion {
    let id = normalise_identifier(value);
    if ITEM_TYPES.contains(&id.as_str()) {
        Conversion::Value(KeyValue::Identifier(id))
    } else {
        Conversion::Ignored
    }
}

/// Rule M5a: names split at the separator and trimmed; blank names are skipped.
fn names_split_at(value: &str, separator: char) -> KeyValue {
    let names = value
        .split(separator)
        .map(crate::script::trim_script)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    KeyValue::List(names)
}

/// D21: the first two words are the name and value; fewer than two words removes the item.
fn sound_parameter(value: &str) -> Conversion {
    let mut words = value.split_whitespace();
    match (words.next(), words.next()) {
        (Some(name), Some(setting)) => Conversion::Value(KeyValue::SoundParameters(vec![(
            name.to_owned(),
            setting.to_owned(),
        )])),
        _ => Conversion::Rejected,
    }
}

/// D20: exactly three words add one model; any other count adds none (and is no error).
fn vehicle_part_model(value: &str) -> KeyValue {
    let added = value.split_whitespace().count() == VEHICLE_PART_MODEL_WORDS;
    KeyValue::VehiclePartModels(u32::from(added))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::keys::{find_item_key, item_key};

    fn convert(key: &str, value: &str) -> Conversion {
        convert_entry(item_key(find_item_key(key).unwrap()), value)
    }

    #[test]
    fn negative_weight_is_raised_to_zero_and_defense_is_capped() {
        assert_eq!(
            convert("Weight", "-2"),
            Conversion::Value(KeyValue::Number(0.0))
        );
        assert_eq!(
            convert("BiteDefense", "150"),
            Conversion::Value(KeyValue::Number(100.0))
        );
    }

    #[test]
    fn item_type_is_namespaced_and_unknown_types_are_ignored() {
        assert_eq!(
            convert("ItemType", "KeyRing"),
            Conversion::Value(KeyValue::Identifier("base:keyring".to_owned()))
        );
        assert_eq!(convert("ItemType", "base:zzz"), Conversion::Ignored);
    }

    #[test]
    fn wrong_shape_values_are_rejected() {
        assert_eq!(convert("Weight", "abc"), Conversion::Rejected);
        assert_eq!(convert("ConditionMax", "5.5"), Conversion::Rejected);
        assert_eq!(convert("Tags", "a;;b"), Conversion::Rejected);
        assert_eq!(convert("SoundParameter", "OnlyName"), Conversion::Rejected);
    }

    #[test]
    fn null_and_blank_mean_no_value_only_for_their_keys() {
        assert_eq!(
            convert("ImpactSound", "null"),
            Conversion::Value(KeyValue::NoValue)
        );
        assert_eq!(
            convert("ImpactSound", "NULL"),
            Conversion::Value(KeyValue::Text("NULL".into()))
        );
        assert_eq!(
            convert("DropSound", ""),
            Conversion::Value(KeyValue::NoValue)
        );
        assert_eq!(
            convert("EquipSound", "null"),
            Conversion::Value(KeyValue::Text("null".into()))
        );
        assert_eq!(
            convert("BreakSound", ""),
            Conversion::Value(KeyValue::Text(String::new()))
        );
    }

    #[test]
    fn accumulating_name_lists_split_and_trim() {
        assert_eq!(
            convert("Palettes", "PalA / PalB"),
            Conversion::Value(KeyValue::List(vec!["PalA".into(), "PalB".into()]))
        );
        assert_eq!(
            convert("SoundParameter", "Foo 3 extra"),
            Conversion::Value(KeyValue::SoundParameters(vec![("Foo".into(), "3".into())]))
        );
        assert_eq!(
            convert("VehiclePartModel", "a b"),
            Conversion::Value(KeyValue::VehiclePartModels(0))
        );
        assert_eq!(convert("Sharpness", "abc"), Conversion::Attribute);
    }
}
