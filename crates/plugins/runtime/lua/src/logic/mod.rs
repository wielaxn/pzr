//! The pure part of the Lua host: the API surface list, installing it into a VM, booting the shipped Lua, the event registry and
//! the probe lines. None of it knows a world; it runs over a [`pz_lua::Lua`] alone.

pub mod boot;
pub mod host;
pub mod install;
pub mod oddities;
pub mod packages;
pub mod probe;
pub mod stubs;
pub mod surface;
