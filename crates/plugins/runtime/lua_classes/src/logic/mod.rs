//! The generator: the API list of the install read into [`surface::SurfaceList`], and the installing of it into a VM as placeholders
//! with the hand-written classes over them. None of it knows a world; it runs over a [`pz_lua::Lua`] alone.

pub mod date_pattern;
pub mod install;
pub mod not_yet_names;
pub mod oddities;
pub mod packages;
pub mod stubs;
pub mod surface;
