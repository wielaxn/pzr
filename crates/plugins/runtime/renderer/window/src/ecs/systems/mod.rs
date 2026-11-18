//! The systems of the presentation plugin, in the order they run.

pub mod ask_scene;
pub mod compose_picture;
pub mod decide_exit;
pub mod end_wait_lap;
pub mod follow_played_character;
pub mod hide_pointer_while_aiming;
pub mod note_floor_items;
pub mod note_object_highlights;
pub mod note_object_swings;
pub mod note_other_bodies;
pub mod note_world_revision;
pub mod plan_aim_marker;
pub mod present_loading;
pub mod present_picture;
pub mod read_window_outcome;
pub mod resize_display;
pub mod take_scene_messages;
