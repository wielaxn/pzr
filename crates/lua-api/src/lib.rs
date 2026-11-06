//! The Lua-visible API: the list of names Lua code can reach, installed into a [`pz_lua::Lua`], plus the hand-written
//! implementations behind them (none yet: every name starts as a placeholder that logs "not implemented").
//!
//! - [`SurfaceList`]: the class, class-table, global-function and event names of the Lua-visible API, read from a
//!   prepared text file (`tools/gen_lua_api` writes it from the oracle runs; later a `pz-prepare` step from the user's
//!   install). The file is game interface data and is never committed; without it the list is empty and the crate
//!   still builds and passes its tests ([`SurfaceList::default`]).
//! - [`install_surface`]: registers every class of a list with the VM and adds the global functions and the
//!   `Events` table.
//! - [`boot_dedicated_server`]: runs the game's library file, our library shim, then the install's shared and server Lua,
//!   with load errors logged and counted in a [`BootReport`].
//! - [`EntityHandleResolver`]: the stale-handle check over the entity store.
//! - [`probe`]: lists what the VM then holds, in the harness file formats (`lua_api_surface`, `lua_boot_globals`).
//!
//! Spec: spec/lua-api/surface.md, spec/lua-api/boot-globals.md. Design: docs/design/lua.md, "Where the API list lives".

mod boot;
mod handles;
mod host;
mod install;
mod oddities;
mod packages;
pub mod probe;
pub mod sim_api;
mod stubs;
mod surface;

pub use boot::{
	BootError, BootReport, FileOutcome, FileReport, LuaFile, MissingModule, MissingName, Pass,
	StartOptions, boot_dedicated_server, boot_dedicated_server_then, collect_files,
	spawn_regions_text, start_dedicated_server,
};
pub use handles::{EntityHandleResolver, SharedEntities, handle_status};
pub use host::{EventError, EventRegistry, HostApi, HostRole};
pub use install::{Installed, InstalledClass, install_surface, install_surface_with};
pub use surface::{
	ClassEntry, ClassTableEntry, ConstantEntry, FiredEvent, FunctionOrigin, GlobalFunctionEntry,
	Member, MemberKind, ShapeEntry, SignatureEntry, SurfaceError, SurfaceList,
};
