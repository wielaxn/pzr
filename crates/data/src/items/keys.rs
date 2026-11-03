//! The item keys the reader knows: how each key's value is read and which item property it sets.
//!
//! The table itself is generated from the spec's TSV files ([`super::key_table`], `tools/gen_item_keys.py`):
//! value kinds from `spec/data/item-key-kinds.tsv` (spec: data.items.parse.001, experiment E11), properties,
//! defaults and scales from `spec/data/item-property-map.tsv` (spec: data.items.properties.001).

use std::cmp::Ordering;

use pz_core::Id;

use super::key_table::ITEM_KEYS;

/// How the value text of a key is read (spec: data.items.parse.001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    /// Rule I1: any text, kept as written.
    Text,
    /// Rule I2: `true` in any case, anything else false.
    Boolean,
    /// Rule I3: a signed 32-bit integer; anything else removes the item.
    Integer,
    /// Rule I4: a 32-bit float; anything else removes the item.
    Number,
    /// Rule I6: `;`-separated elements; replaced as a whole by a later definition (rule M5).
    List,
    /// Rule I6 list whose later definitions append their elements (rule M4: `EvolvedRecipe`).
    AppendedList,
    /// Rule I7: a set of namespaced identifiers that accumulates across definitions (rule M3).
    IdentifierSet,
    /// Rule I8: the item type.
    ItemType,
    /// Rule M5a: `;`-separated names, appended across entries unless already present (`ResearchableRecipes`).
    UniqueAppendedList,
    /// Rule M5a: `/`-separated palette names, appended across entries (`Palettes`).
    Palettes,
    /// Derived rule D21: a parameter name and value; names accumulate (`SoundParameter`).
    SoundParameter,
    /// Derived rule D20: three words add one vehicle part model (`VehiclePartModel`).
    VehiclePartModel,
    /// Derived rule C4: an attribute of the item's attributes component; sets no item property.
    Attribute,
}

/// One known item key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemKey {
    /// The key in lowercase (keys are case-insensitive, rule 10).
    pub name: &'static str,
    /// How its value is read.
    pub kind: KeyKind,
    /// The item property it sets, when one was identified.
    pub property: Option<ItemProperty>,
}

/// The item property a key sets: its value when the key is absent, and how the script value is scaled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemProperty {
    pub default: PropertyDefault,
    pub scale: Scale,
}

/// The value of a property for an item that does not set its key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropertyDefault {
    /// The property has no value.
    Absent,
    Boolean(bool),
    Integer(i32),
    Number(f64),
    Text(&'static str),
    EmptyList,
    EmptySet,
}

/// How a key's number becomes the property's number (property-map `scale` column).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scale {
    Unchanged,
    /// The script value divided by this, in 32-bit float arithmetic (for example a colour component 0 to 255
    /// shown as 0 to 1).
    DividedBy(f32),
}

/// Marker type for ids of item keys: the index of the key in the key table.
#[derive(Debug)]
pub enum ItemKeyKind {}

/// The id of a known item key.
pub type ItemKeyId = Id<ItemKeyKind>;

/// Number of known item keys.
pub const ITEM_KEY_COUNT: usize = ITEM_KEYS.len();

/// The key named `name`, compared case-insensitively (rule 10); `None` for an unknown key, which is ignored.
pub fn find_item_key(name: &str) -> Option<ItemKeyId> {
    ITEM_KEYS
        .binary_search_by(|key| compare_ignoring_ascii_case(key.name, name))
        .ok()
        .and_then(|slot| u32::try_from(slot).ok())
        .map(ItemKeyId::new)
}

/// The description of a known key.
pub fn item_key(id: ItemKeyId) -> &'static ItemKey {
    &ITEM_KEYS[id.slot()]
}

/// Every known key with its id, in name order.
pub fn all_item_keys() -> impl Iterator<Item = (ItemKeyId, &'static ItemKey)> {
    ITEM_KEYS
        .iter()
        .enumerate()
        .map(|(slot, key)| (ItemKeyId::new(slot as u32), key))
}

/// Orders the lowercase table name against the script's key as if the script key were lowercased, without
/// allocating.
fn compare_ignoring_ascii_case(table_name: &str, script_key: &str) -> Ordering {
    let script_lower = script_key.bytes().map(|b| b.to_ascii_lowercase());
    table_name.bytes().cmp(script_lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_found_in_any_case() {
        let id = find_item_key("Weight").unwrap();
        assert_eq!(find_item_key("WEIGHT"), Some(id));
        assert_eq!(item_key(id).name, "weight");
        assert_eq!(item_key(id).kind, KeyKind::Number);
    }

    #[test]
    fn unknown_keys_are_not_found() {
        assert_eq!(find_item_key("FooBar"), None);
        assert_eq!(find_item_key(""), None);
    }

    #[test]
    fn key_table_is_sorted_and_unique_for_lookup() {
        assert!(ITEM_KEYS.windows(2).all(|w| w[0].name < w[1].name));
        assert!(all_item_keys().all(|(id, key)| find_item_key(key.name) == Some(id)));
    }
}
