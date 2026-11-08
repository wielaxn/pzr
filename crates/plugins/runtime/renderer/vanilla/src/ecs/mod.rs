//! The vanilla view's passes as systems of the renderer's app: the world pass and the depth and stencil buffer it draws with in the
//! Canvas stage of the scene app, and the final pass in the Compose stage of the app of the thread that owns the swapchain.
//!
//! Each plugin replaces the system of the shared crate that draws through the [`WorldPainter`](pz_render_shared::view::WorldPainter)
//! seam, so a program that opens the app with these plugins needs no painter.

pub mod compose_plugin;
pub mod resources;
pub mod scene_plugin;
pub mod systems;

pub use compose_plugin::VanillaComposePlugin;
pub use scene_plugin::VanillaScenePlugin;
