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

pub use ecs::interface_audio::InterfaceAudio;
pub use ecs::lua_host::{DEFAULT_SURFACE_LIST, ImplementedApi, ImplementedClass, LuaHost};
pub use ecs::lua_thread::{
	DeliveryFailure, clear_registry, deliver, fire_now, fire_paused_tick, install_registry,
};
pub use ecs::plugin::LuaPlugin;
pub use ecs::resources::lua_events::{LuaEventErrors, LuaEvents};
pub use ecs::resources::lua_tick_count::LuaTickCount;
pub use ecs::tick_events_plugin::LuaTickEventsPlugin;
pub use ecs::shared_sound_backend::SharedSoundBackend;
pub use logic::boot::{
	BootError, BootReport, ClientStart, FileOutcome, FileReport, LuaFile, MissingModule,
	MissingName, Pass, ResolutionChange, StartKind, StartOptions, TermsScreen, boot_client_then,
	boot_dedicated_server, boot_dedicated_server_then, collect_files, spawn_regions_text,
	start_client, start_dedicated_server,
};
pub use logic::boot::{Runner, run_server_folder};
pub use logic::flow::{FlowContext, Machine, ProcessExit, Screen};
pub use logic::frame::{
	FrameReport, UpdateResult, begin_frame, render_interface, run_menu_frame, update_interface,
};
pub use logic::host::{EventError, EventRegistry, HostApi, HostRole};
pub use logic::install::{
	Installed, InstalledClass, install_surface, install_surface_in, install_surface_with,
};
pub use logic::probe;
pub use logic::sim_probe::{ProbeFiles, ProbeHost, ProbeRun, ProbeSet};
pub use logic::sound_scripts::{read_install_sound_table, sound_table_of};
pub use logic::stubs::{NotYetLog, PlaceholderStyle};
pub use logic::surface::{
	ClassEntry, ClassTableEntry, ConstantEntry, FiredEvent, FunctionOrigin, GlobalFunctionEntry,
	Member, MemberKind, ShapeEntry, SignatureEntry, SurfaceError, SurfaceList,
};
pub use pz_lua_classes::sim_api;
pub use pz_lua_classes::support::client::human_look::HumanLook;
pub use pz_lua_classes::support::client::key_names::key_code_of_name;
pub use pz_lua_classes::support::client::live_camera::LiveCamera;
pub use pz_lua_classes::support::client::map_data_registry::{MapDataRegistry, RegistrationKind};
pub use pz_lua_classes::support::client::moodle_kind::MoodleKind;
pub use pz_lua_classes::support::client::moodle_levels::MoodleLevels;
pub use pz_lua_classes::support::client::started_world::{StartPlace, StartedWorld};
pub use pz_lua_classes::support::client::zone_book::{ZoneBook, ZoneKind};
pub use pz_lua_classes::support::loot::tables_reader::read_tables as read_loot_tables;
pub use pz_lua_classes::support::close_failed_clips::CLOSE_FAILED_CLIPS;
pub use pz_lua_classes::support::skip_new_game_intro_wait::SKIP_NEW_GAME_INTRO_WAIT;
pub use pz_lua_classes::support::random_seed::random_seed_from;
pub use pz_lua_classes::support::handles::{
	CHARACTER_KIND, character_bits, character_of, handle_status,
};
pub use pz_lua_classes::support::sound::SharedBackend;
pub use pz_lua_classes::support::client::model_preview_state::ModelPreviewState;
pub use types::character_dress::{CharacterDress, WornGarment};
pub use types::game_link::GameLink;
pub use types::game_speed::GameSpeed;
pub use types::lua_event::{EventArgument, LuaEvent};
