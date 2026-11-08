//! The renderer as a plugin: a second `App` on the scene thread, run on request (ecs.md 12.10).
//!
//! A host puts a [`PictureRequest`](crate::types::picture_request::PictureRequest) and a [`Snapshot`] into the resources, ticks the
//! runner once and takes the [`PictureOutput`]. The five stages of [`RenderStage`] each hold single-purpose systems that hand typed
//! values to each other (`handoffs`).

pub mod compose_plugin;
pub mod conditions;
pub mod handoffs;
pub mod plugin;
pub mod resources;
pub mod stages;
pub mod systems;

pub use compose_plugin::ComposePlugin;
pub use plugin::RendererPlugin;
pub use resources::output::PictureOutput;
pub use resources::request::RenderRequest;
pub use resources::snapshot::{SharedWorld, Snapshot};
pub use stages::RenderStage;
