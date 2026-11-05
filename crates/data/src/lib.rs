//! Read-only parsers for the user's install data. So far: script files and the items, fluids, energies, craft
//! recipes, evolved recipes, fixings, timed actions, models, sounds, vehicles, vehicle templates, traits,
//! professions and the small script kinds they define.
//!
//! - [`script`]: the text format every script kind shares (comments, blocks, entries) and the order in which the
//!   base game's and mods' script files are read. spec: data.scripts.grammar.001, data.scripts.order.001.
//! - [`items`]: `item` blocks merged into items with typed properties, as Lua sees them through the script
//!   manager. spec: data.items.parse.001, data.items.properties.001, data.items.override.001, data.items.api.001.
//! - [`fluids`]: `fluid` and `energy` blocks (spec `spec/data/fluids.md`).
//! - [`recipes`]: `craftRecipe` blocks and entity recipes, linked to the items (spec `spec/data/craft-recipes.md`).
//! - [`evolved_recipes`], [`fixings`], [`timed_actions`], [`model_scripts`], [`sound_scripts`]: the small script
//!   kinds with a Lua view (specs `spec/data/evolved-recipes.md`, `fixing.md`, `timed-actions.md`, `models.md`,
//!   `sounds.md`).
//! - [`vehicle_scripts`]: `vehicle` and `template vehicle` blocks, merged and finished into vehicles with parts,
//!   areas, wheels, seats and physics shapes (spec `spec/data/vehicles.md`).
//! - [`character_definitions`]: trait and profession definitions (spec `spec/data/character-definitions.md`).
//! - [`small_kinds`]: mannequins, sound timelines, clocks, physics shapes, animation meshes, engine RPM tables and
//!   runtime animations (spec `spec/data/small-kinds.md`).
//! - [`ragdolls`]: ragdoll and physics hit reaction scripts as the physics lists they fill (spec `spec/data/ragdolls.md`).
//! - [`xui_skins`]: UI skins built from `xuiSkin` scripts and their imports, style variables and the system colours
//!   (spec `spec/data/xui-skins.md`); [`entities`]: entity scripts and their components (spec
//!   `spec/data/entity-components.md`); [`unused_kinds`]: string lists, item and fluid filters, unique recipes and legacy
//!   recipes (spec `spec/data/unused-kinds.md`).
//! - [`tiles`]: tile definition files and the sprite name table (spec `spec/data/tile-definitions.md`).
//! - [`maps`]: map folders, cell headers and squares, rooms and buildings, zombie intensity, collision summaries
//!   and the objects a new chunk gets from its tiles (spec `spec/data/map-files.md`).
//! - [`animsets`]: animation set and action group XML with its inheritance (spec `spec/data/anim-sets.md`), read
//!   with the small [`xml`] reader.
//! - [`options`]: sandbox, server and client option tables, their files, presets and flags (specs
//!   `spec/data/{sandbox,server,client}-options.md`).
//! - [`translations`]: language folders, the 30 text tables, `getText` and the named lookups (spec
//!   `spec/data/translations.md`).
//! - [`radio`]: radio and television channels, scripts, broadcasts and lines (spec `spec/data/radio-data.md`).
//! - [`mods`]: mod folders, `mod.info`, availability, the enabled list and Lua file order (spec
//!   `spec/data/mods-layout.md`).
//! - [`profanity`], [`misc_formats`]: the profanity word check, tracer files, sprite padding and workshop tags (spec
//!   `spec/data/misc-formats.md`).
//! - [`appearance`]: clothing items, outfits, decals, the file guid table, hair, beard and voice styles, and the random
//!   choices of dressing a character (specs `spec/data/clothing-outfits.md`, `spec/data/hair-voice.md`).
//! - [`load_scripts`] reads every file once for all of them; [`hashing`] and [`tables`] hold the hash orders and
//!   the install's translation and clothing tables.
//!
//! Nothing here writes to the install. Problems inside scripts are reported as [`script::LoadProblem`]s and do
//! not stop the load (the game logs them and carries on); only unreadable folders are [`DataError`]s. The
//! parser never panics on any input text.
//!
//! The engine-side harness probe is `examples/probe`
//! (`cargo run -p pz-data --example probe -- items|fluids|recipes|scripts|tiles|maps`),
//! which writes the dumps compared by `tools/parity/data_{items,fluids,recipes,scripts}/compare.py`. The probe of the file
//! formats above is `examples/formats_probe` (`options|translations|radio|mods|misc`), compared by
//! `tools/parity/data_{options,translations,radio,mods,misc_formats}/compare.py`.

pub mod animsets;
pub mod appearance;
pub mod character_definitions;
pub mod entities;
mod error;
pub mod evolved_recipes;
pub mod fixings;
pub mod fluids;
pub mod hashing;
pub mod items;
mod loaded;
pub mod maps;
pub mod misc_formats;
pub mod model_scripts;
pub mod mods;
pub mod options;
pub mod profanity;
pub mod radio;
pub mod ragdolls;
pub mod recipes;
pub mod script;
pub mod seed_random;
pub mod small_kinds;
pub mod sound_scripts;
pub mod tables;
#[cfg(test)]
mod test_support;
pub mod tiles;
pub mod timed_actions;
pub mod translations;
pub mod unused_kinds;
pub mod vehicle_scripts;
pub mod xml;
pub mod xui_skins;

pub use error::DataError;
pub use loaded::{
	LoadedScripts, WorldLoadError, load_script_texts, load_scripts, load_world, world_or_refusal,
};
