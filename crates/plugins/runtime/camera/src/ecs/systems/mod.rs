//! The systems of the controls plugin, one rule each. The viewer camera's systems come first, the stock camera's in the order of its frame
//! (spec O1 of `spec/render/camera.md`).

pub mod choose_auto_zoom_target;
pub mod choose_pan_source;
pub mod drag_camera;
pub mod pan_camera;
pub mod publish_aim_input;
pub mod publish_camera_frame;
pub mod publish_free_camera_frame;
pub mod quit_on_escape;
pub mod recentre_on_character;
pub mod reset_camera;
pub mod reset_zoom_on_resize;
pub mod sample_camera_input;
pub mod scroll_zoom_target;
pub mod step_zoom;
pub mod update_pan;
pub mod zoom_camera;
