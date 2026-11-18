//! The module loader (spec/mods/pzr-layout.md PM1.8, sections 3 and 4): discovery, the player's settings, the session's module list with its
//! order, dependencies, conflicts and game, and the Lua file lists per role.

mod dependencies;
pub mod discovery;
pub mod lua_list;
mod ordering;
mod refusals;
pub mod session;
pub mod settings;
pub mod state;

pub use dependencies::version_fits;
pub use discovery::{Discovered, Discovery, MANIFEST_FILE, Module, discover, load_module_folder};
pub use lua_list::{DemandSet, ExternalLua, LuaEntry, LuaLists, module_chunk_name};
pub use session::Session;
pub use settings::{ModuleSettings, VanillaState};
pub use state::{Game, ModuleEntry, ModuleState, SessionInputs, WorkshopMod};
