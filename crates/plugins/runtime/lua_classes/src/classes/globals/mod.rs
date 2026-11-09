//! The classes of the package `globals`, one file per class.

#[path = "Globals.rs"]
#[allow(
	clippy::module_inception,
	reason = "the module mirrors the Lua package and the class of the same name"
)]
pub mod globals;
#[path = "SoundGlobals.rs"]
pub mod sound_globals;
