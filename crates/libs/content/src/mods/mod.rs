//! Mod folders: `mod.info`, the version folder, availability, the enabled list and the Lua file order.
//! spec: data.mods.layout.001 (`spec/data/mods-layout.md`).
//!
//! - [`version`]: which sub-folder of a mod holds this game version's files.
//! - [`info`]: the `mod.info` reader with its "line contains key" quirks.
//! - [`world`]: the folders of a mods folder, availability and the enabled list in load order.
//! - [`lua_order`]: the order Lua files run in.
//! - [`order`]: the one load-order function of mods, modules and the vanilla game.
//!
//! The overlay table of the other specs (a mod file replacing an install file of the same relative path) uses the same
//! folder rules; the readers of each file kind apply them themselves.

pub mod info;
pub mod lua_order;
pub mod order;
pub mod version;
pub mod world;

pub use info::{InvalidMod, ModInfo, VersionBound, read_mod_info};
pub use version::{GAME_VERSION, choose_version_folder, folder_version};
pub use world::{ModFolder, ModWorld};
