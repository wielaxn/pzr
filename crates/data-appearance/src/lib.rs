//! Clothing, outfits, decals, hair, beard and voice styles: the files that decide how a person looks. The random
//! choices made when a character is dressed are in `pz-actors` (`looks`). spec: data.clothing.outfits.001, data.clothing.items.001,
//! data.clothing.decals.001, data.hair.styles.001, data.voice.styles.001
//! (`spec/data/clothing-outfits.md`, `spec/data/hair-voice.md`).
//!
//! - [`reading`]: the reading rules every file shares (last value wins, lists, booleans, whole and decimal numbers).
//! - [`files`]: the game's folder and the mods' version and `common/` folders as sources of files.
//! - [`xml_binding`]: the shared XML loader with `x_include` and `x_extends` (outfit file, clothing item files).
//! - [`guid_table`]: the file guid table with its mod prefixes.
//! - [`clothing_table`]: the base game's clothing file table, as the item rules read it.
//! - [`clothing_item`], [`decals`], [`hair`], [`beard`], [`voice`], [`outfits`]: the records of each file kind.
//! - [`data`]: reads and merges all of them for a game run ([`AppearanceData`]).
//! - [`sorted_names`], [`text_order`], [`merge`]: sorted lists, name comparison and the merge rule.

pub mod beard;
pub mod clothing_item;
pub mod clothing_table;
pub mod data;
pub mod decals;
pub mod files;
pub mod guid_table;
pub mod hair;
pub mod merge;
pub mod outfits;
pub mod reading;
pub mod sorted_names;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod text_order;
pub mod voice;
pub mod xml_binding;

#[cfg(test)]
mod tests;

pub use data::AppearanceData;
pub use files::{AppearanceSource, DiskFolder, FileStore, MemoryFolder};
