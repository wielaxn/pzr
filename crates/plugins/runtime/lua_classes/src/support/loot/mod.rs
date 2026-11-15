//! Loot for the containers of the Lua's world: the tables read from the Lua the game loaded, the sandbox options, the container's surroundings on the
//! map and the fill itself (loot-spawning.md LT1 to LT8, loot-decay.md L1 to L13).

pub mod cache;
pub mod fill;
pub mod place;
pub mod settings;
pub mod tables_reader;
