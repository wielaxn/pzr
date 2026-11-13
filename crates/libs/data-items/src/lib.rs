//! Readers for the script kinds that describe items and what is made of them. They read the script text format and the
//! value readers of `pz-data`; the other script kinds have crates of their own.
//!
//! - [`items`]: `item` blocks merged into items with typed properties, as Lua sees them through the script
//!   manager. spec: data.items.parse.001, data.items.properties.001, data.items.override.001, data.items.api.001.
//! - [`creation_tables`]: the tables the engine's item creation functions draw from (spec `spec/sim/item-oncreate.md`).
//! - [`fluids`]: `fluid` and `energy` blocks (spec `spec/data/fluids.md`).
//! - [`recipes`]: `craftRecipe` blocks and entity recipes, linked to the items (spec `spec/data/craft-recipes.md`).
//! - [`evolved_recipes`], [`fixings`]: the small script kinds with a Lua view (specs `spec/data/evolved-recipes.md`,
//!   `fixing.md`).
//! - [`unused_kinds`]: string lists, item and fluid filters, unique recipes and legacy recipes (spec
//!   `spec/data/unused-kinds.md`).
//! - [`item_world`]: the item side of the world read at once (items, fluids, recipes, evolved recipes, linked); the layer
//!   above, `pz-content`, reads every script kind once and also holds the mod folders, availability, the enabled list and
//!   the Lua file order (spec `spec/data/mods-layout.md`).
//!
//! Problems inside scripts are reported as [`pz_data::script::LoadProblem`]s and do not stop the load (the game logs
//! them and carries on); only unreadable folders are [`pz_data::DataError`]s. The parser never panics on any input text.
//!
//! The engine-side harness probe is `examples/data_items_probe`
//! (`cargo run -p pz-data-items --example data_items_probe -- fluids`), which writes the dump compared by
//! `tools/parity/data_fluids/compare.py`. The dumps of the items and of all script kinds together (`scripts`, `recipes`,
//! `legacy-kinds`) are written by `pz-items`' `items_probe` and `pz-content`'s `content_probe`.

pub mod creation_tables;
pub mod evolved_recipes;
pub mod fixings;
pub mod fluids;
pub mod item_world;
pub mod items;
pub mod recipes;
pub mod unused_kinds;
