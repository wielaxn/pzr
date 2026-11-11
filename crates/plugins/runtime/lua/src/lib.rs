//! The Lua-visible API: the list of names Lua code can reach, installed into a [`pz_lua::Lua`], plus the hand-written
//! implementations behind them.
//!
//! - [`SurfaceList`]: the class, class-table, global-function and event names of the Lua-visible API, read from a
//!   prepared text file (`tools/gen_lua_api` writes it from the oracle runs; later a `pz-prepare` step from the user's
//!   install). The file is game interface data and is never committed; without it the list is empty and the crate
//!   still builds and passes its tests ([`SurfaceList::default`]).
//! - [`install_surface`]: registers every class of a list with the VM and adds the global functions and the
//!   `Events` table.
//! - [`boot_dedicated_server`]: runs the game's library file, our library shim, then the install's shared and server Lua,
//!   with load errors logged and counted in a [`BootReport`].
//! - [`probe`]: lists what the VM then holds, in the harness file formats (`lua_api_surface`, `lua_boot_globals`).
//! - [`sim_api`]: the classes the scenario runner and the shipped Lua call, over the characters, items, clock and sound; they live in
//!   `pz-lua-classes`, one file per class, and are re-exported here.
//!
//! The crate is laid out like the other plugins: `logic` is the pure part, `ecs` the part that touches the world.
//!
//! Spec: spec/lua-api/surface.md, spec/lua-api/boot-globals.md. Design: docs/design/lua.md, "Where the API list lives".

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::lua_host::{DEFAULT_SURFACE_LIST, ImplementedApi, ImplementedClass, LuaHost};
pub use ecs::lua_thread::{DeliveryFailure, clear_registry, deliver, install_registry};
pub use ecs::plugin::LuaPlugin;
pub use ecs::resources::lua_events::{LuaEventErrors, LuaEvents};
pub use ecs::shared_sound_backend::SharedSoundBackend;
pub use logic::boot::{
	BootError, BootReport, ClientStart, FileOutcome, FileReport, LuaFile, MissingModule,
	MissingName, Pass, ResolutionChange, StartOptions, TermsScreen, boot_client_then,
	boot_dedicated_server, boot_dedicated_server_then, collect_files, spawn_regions_text,
	start_client, start_dedicated_server,
};
pub use logic::frame::{
	FrameReport, UpdateResult, begin_frame, render_interface, run_menu_frame, update_interface,
};
pub use logic::host::{EventError, EventRegistry, HostApi, HostRole};
pub use logic::install::{
	Installed, InstalledClass, install_surface, install_surface_in, install_surface_with,
};
pub use logic::probe;
pub use logic::stubs::{NotYetLog, PlaceholderStyle};
pub use logic::surface::{
	ClassEntry, ClassTableEntry, ConstantEntry, FiredEvent, FunctionOrigin, GlobalFunctionEntry,
	Member, MemberKind, ShapeEntry, SignatureEntry, SurfaceError, SurfaceList,
};
pub use pz_lua_classes::sim_api;
pub use pz_lua_classes::support::client::key_names::key_code_of_name;
pub use pz_lua_classes::support::handles::{
	CHARACTER_KIND, character_bits, character_of, handle_status,
};
pub use types::lua_event::{EventArgument, LuaEvent};
