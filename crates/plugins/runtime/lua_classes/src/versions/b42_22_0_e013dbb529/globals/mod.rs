//! The classes of the package `globals`, one file per class.

#[path = "CharacterGlobals.rs"]
pub mod character_globals;
#[path = "ClientGlobals.rs"]
pub mod client_globals;
#[path = "ClimateGlobals.rs"]
pub mod climate_globals;
#[path = "DebugGlobals.rs"]
pub mod debug_globals;
#[path = "FileGlobals.rs"]
pub mod file_globals;
#[path = "FlowGlobals.rs"]
pub mod flow_globals;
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
#[path = "NetworkGlobals.rs"]
pub mod network_globals;
#[path = "OptionsGlobals.rs"]
pub mod options_globals;
#[path = "SoundGlobals.rs"]
pub mod sound_globals;
#[path = "VideoGlobals.rs"]
pub mod video_globals;
#[path = "WorldSetupGlobals.rs"]
pub mod world_setup_globals;
