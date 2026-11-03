//! Clothing, outfits, decals, hair, beard and voice styles: the files that decide how a person looks, and the
//! random choices made when a character is dressed. spec: data.clothing.outfits.001, data.clothing.items.001,
//! data.clothing.decals.001, data.hair.styles.001, data.voice.styles.001
//! (`spec/data/clothing-outfits.md`, `spec/data/hair-voice.md`).
//!
//! - [`reading`]: the reading rules every file shares (last value wins, lists, booleans, whole and decimal numbers).
//! - [`files`]: the game's folder and the mods' version and `common/` folders as sources of files.
//! - [`xml_binding`]: the shared XML loader with `x_include` and `x_extends` (outfit file, clothing item files).
//! - [`guid_table`]: the file guid table with its mod prefixes.
//! - [`clothing_item`], [`decals`], [`hair`], [`beard`], [`voice`], [`outfits`]: the records of each file kind.
//! - [`data`]: reads and merges all of them for a game run ([`AppearanceData`]).
//! - [`dressing`]: wearing an outfit (statistical; draws come from the caller's generator).
//! - [`hair_choice`]: the hair, beard and hair colour drawn for an outfit (statistical).
//! - [`sorted_names`], [`text_order`], [`merge`]: sorted lists, name comparison and the merge rule.
//!
//! The tables that the game's Lua fills (body locations, default clothing, hair definitions) are inputs of
//! [`dressing`] and [`hair_choice`]; the Lua runtime will fill them when it exists.

pub mod beard;
pub mod clothing_item;
pub mod data;
pub mod decals;
pub mod dressing;
pub mod files;
pub mod guid_table;
pub mod hair;
pub mod hair_choice;
pub mod merge;
pub mod outfits;
pub mod reading;
pub mod sorted_names;
pub mod text_order;
pub mod voice;
pub mod xml_binding;

#[cfg(test)]
mod tests;

pub use data::AppearanceData;
pub use files::{AppearanceSource, DiskFolder, FileStore, MemoryFolder};
