//! What the presentation systems share. Everything the program makes after the window and the GPU are open sits in a [`late::Late`]
//! slot that the plugin inserts empty.

pub mod aim_marker;
pub mod client_setup;
pub mod composer;
pub mod frame_laps;
pub mod game_world;
pub mod late;
pub mod played_body_state;
pub mod played_floor_items;
pub mod played_object_highlights;
pub mod played_object_swings;
pub mod played_other_bodies;
pub mod played_place;
pub mod played_sky;
pub mod presentation;
