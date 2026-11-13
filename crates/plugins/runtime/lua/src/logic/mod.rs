//! The pure part of the Lua host: booting the shipped Lua, the event registry and the probe lines. None of it knows a world; it runs
//! over a [`pz_lua::Lua`] alone. The API surface list, its install into a VM and the placeholders come from `pz-lua-classes`.

pub mod boot;
pub mod flow;
pub mod frame;
pub mod host;
pub mod probe;
pub mod sim_probe;
pub mod sound_scripts;

pub use pz_lua_classes::logic::{install, oddities, packages, stubs, surface};
