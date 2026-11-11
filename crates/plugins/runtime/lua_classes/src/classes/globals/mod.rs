//! The classes of the package `globals`, one file per class.

#[path = "ClientGlobals.rs"]
pub mod client_globals;
#[path = "Globals.rs"]
#[allow(
	clippy::module_inception,
	reason = "the module mirrors the Lua package and the class of the same name"
)]
pub mod globals;
#[path = "InputGlobals.rs"]
pub mod input_globals;
#[path = "JoypadGlobals.rs"]
pub mod joypad_globals;
#[path = "OptionsGlobals.rs"]
pub mod options_globals;
#[path = "SoundGlobals.rs"]
pub mod sound_globals;
