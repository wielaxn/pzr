//! What the install and its mods hold, put together: the layer above the file readers of `pz-data`.
//!
//! - [`mods`]: mod folders, `mod.info`, the version folder, availability, the enabled list and the order the Lua files
//!   run in (spec `spec/data/mods-layout.md`). It decides which sources the readers get and in what order.
//! - [`load_scripts`] reads every script file once and gives each block kind's reader its blocks; the recipes are
//!   linked to the items and the errors that refuse the world are collected ([`load_world`], [`world_or_refusal`]).
//!   [`LoadedScripts`] holds the result (spec `spec/data/item-scripts.md` "Files and order", `script-kinds.md`,
//!   `craft-recipes.md` O6, V7).
//!
//! Nothing here writes to the install. The engine-side harness probe is `examples/content_probe`
//! (`cargo run -p pz-content --example content_probe -- scripts|recipes|legacy-kinds|mods`).

mod loaded;
pub mod mods;

pub use loaded::{
	LoadedScripts, WorldLoadError, load_script_texts, load_scripts, load_world, world_or_refusal,
};
