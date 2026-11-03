//! Item scripts: `item` blocks turned into items with typed, Lua-visible properties
//! (specs `spec/data/item-scripts.md` and `spec/data/item-derived-properties.md`).
//!
//! Load path: [`load_items`] lists the script files in load order, [`ItemReader::read_file`] reads each file's
//! modules, notes their model names and applies every `item` definition onto the item of its full type
//! ([`merge`] rules), and [`ItemReader::finish`] registers the items: registry ids, script versions and model
//! names, leaving out removed, obsolete, disabled and debug-only items. [`ItemScript::property`] gives the value
//! Lua sees for each key's property; the values that follow from several keys (components, ...)
//! are read by the typed accessors of [`ItemScript`]. The rules built on those values (loot type, skill levels, discomfort, the initial fluid amount) are in
//! `pz-items`. Display names and clothing assets need install tables ([`tables`]).

mod accessors;
mod catalog;
mod components;
mod convert;
mod evolved_entry;
mod fluid_container;
mod item;
mod key_table;
mod keys;
mod load;
mod merge;
mod models;
mod tags;
mod values;

#[cfg(test)]
mod tests;

pub use crate::tables;
pub use catalog::{ItemCatalog, ItemLoad, LoadProblem};
pub(crate) use components::merge_component_block;
pub use components::{ATTRIBUTE_NAMES, Component, ComponentKind};
pub use convert::{ITEM_TYPES, KeyValue};
pub use evolved_entry::{EvolvedRecipeEntry, parse_evolved_recipe_entry};
pub use fluid_container::FluidContainerSettings;
pub use item::{ItemScript, MODULE_SEPARATOR, PropertyValue, RecipeValues};
pub use keys::{
    ITEM_KEY_COUNT, ItemKey, ItemKeyId, ItemProperty, KeyKind, PropertyDefault, Scale,
    all_item_keys, find_item_key, item_key,
};
pub use load::{ItemReader, item_name_of_header, load_items};
pub use models::ModelIndex;
pub use tags::{RegisteredTag, is_registered_tag, registered_tag_hash, registered_tags};
pub use values::{
    DEFAULT_NAMESPACE, normalise_identifier, read_boolean, read_integer, read_number,
};
