//! What the presentation systems share. Everything the program makes after the window and the GPU are open sits in a [`late::Late`]
//! slot that the plugin inserts empty.

pub mod client_setup;
pub mod composer;
pub mod frame_laps;
pub mod late;
pub mod presentation;
