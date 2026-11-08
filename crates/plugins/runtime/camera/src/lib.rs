//! The camera plugin: the place the view looks at and its zoom, and the systems that move them from the player's actions.
//!
//! - [`types`]: [`types::client_action::ClientAction`], the things the player can ask of the view (and the key that quits).
//! - [`logic`]: the [`logic::camera::Camera`] (pan, drag, zoom, follow), the [`logic::zoom::ZoomLevel`] steps and how actions are asked about.
//! - [`ecs`]: [`ecs::plugin::ClientControlsPlugin`] binds the keys and runs the quit, reset, zoom, drag and pan systems each frame.

pub mod ecs;
pub mod logic;
pub mod types;
