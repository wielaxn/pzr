//! The classes of the package `fmod`, one file per class.

#[path = "fmod/mod.rs"]
#[allow(
	clippy::module_inception,
	reason = "the module mirrors the Lua package and the class of the same name"
)]
pub mod fmod;
