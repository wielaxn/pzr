//! The Lua host as a plugin: the shared sound backend, the Lua event mailbox, and the boundary steps that carry Rust events to Lua.

pub mod lua_host;
pub mod lua_thread;
pub mod plugin;
pub mod resources;
pub mod shared_sound_backend;
pub mod systems;
