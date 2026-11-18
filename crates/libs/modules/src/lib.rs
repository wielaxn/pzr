//! The pzr module system (spec/mods/pzr-layout.md): the manifest parser and validator (`module.toml`, the glob rules of a module's Lua), the loader
//! (discovery by location, order, dependencies, conflicts, the Lua file lists per role) and the shipped-files check and repair.
//!
//! "Package" in the spec means a Cargo package; the thing this crate loads is a module.

pub mod builtin;
pub mod bundle;
pub mod cli;
pub mod files;
pub mod glob;
pub mod loader;
pub mod lua_plan;
pub mod manifest;
pub mod refusal;
pub mod release_gate;
pub mod role;
pub mod run;

pub use files::ModuleFiles;
pub use glob::{Glob, GlobError};
pub use loader::{
	DemandSet, Discovery, ExternalLua, Game, LuaEntry, LuaLists, Module, ModuleEntry,
	ModuleSettings, ModuleState, Session, SessionInputs, VanillaState, WorkshopMod, discover,
	load_module_folder,
};
pub use lua_plan::{LuaPlan, Planned, PlannedFile, plan_lua};
pub use manifest::is_namespace;
pub use manifest::{Manifest, Parsed, parse_manifest};
pub use refusal::{Refusal, RefusalKind, Warning};
pub use release_gate::check_shipped_modules;
pub use role::{Role, SessionKind};
