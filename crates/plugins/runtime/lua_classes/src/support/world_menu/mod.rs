//! The facts the world menu's builder asks the engine (spec: sim/world-interaction.md WI40 to WI51): what a door, a window or a square is to the played
//! character, as plain tables, and the engine's own Lua that builds the menu from them (`crates/plugins/runtime/lua_classes/lua/world_menu/`).
//!
//! The builder is installed on the class table of `ISWorldObjectContextMenuLogic` as the shipped Lua calls it (`fetch`, `createMenuEntries`).

mod door_facts;
mod install;
mod object_facts;
mod player_facts;
mod window_facts;

pub use install::install;
