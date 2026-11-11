//! The dev mode `--menu`: the window shows the main menu the shipped interface Lua builds. It is a way to see the drawn interface, not the game's
//! own flow: no game state runs and the mouse and keys do not reach the interface yet (interface step U4; the wiring of the game states is U6).

pub mod lua_menu;
