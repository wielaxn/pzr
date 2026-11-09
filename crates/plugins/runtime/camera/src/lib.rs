//! The camera plugin: the stock camera whole (follow, pan, zoom, viewport; spec `spec/render/camera.md`) and the free viewer camera of
//! this client.
//!
//! - [`types`]: [`types::client_action::ClientAction`], the things the player can ask of the view (and the key that quits).
//! - [`logic`]: the rules as functions over plain numbers: the offsets, the pan targets and rates, the zoom list and steps, the viewports;
//!   and the viewer's [`logic::camera::Camera`].
//! - [`ecs`]: [`ecs::plugin::ClientControlsPlugin`] binds the keys and runs the frame systems; [`ecs::resources::frame::CameraFrame`] is the
//!   state it publishes each frame for the renderer, the picker, the Lua API and the audio parameter. The program tells the camera
//!   whom to follow through [`ecs::resources::follow::FollowedCharacter`].

pub mod ecs;
pub mod logic;
pub mod types;
