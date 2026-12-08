//! The normal start: the window shows the main menu the shipped interface Lua builds and runs the game states behind it (the state machine of
//! interface step U6). The mouse and keys reach the interface, and the menu's sounds play through the audio backend the settings ask for
//! (`pz_lua_api::InterfaceAudio`).

pub mod lua_menu;
pub mod preview_scenes;
pub mod start;
