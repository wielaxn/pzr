//! The isometric view that reproduces the vanilla look; the parity target.
//!
//! This is the GPU half of the renderer: it draws the [`pz_render_shared::frame::Frame`] a shot describes and
//! draws it into a texture the caller owns, or reads the picture back ([`GpuContext`] opens a device without a surface). The scene,
//! projection, sprites and sidecar are in `pz-render-shared`.
//!
//! - [`create_view`]: the one factory; the view it makes implements `pz_render_shared::view::RenderView`.
//! - [`renderer`]: the pipelines and the draw of one frame: the world pass, then the final pass.

#![recursion_limit = "256"]

mod final_pass;
pub mod renderer;
mod targets;
mod tile_pipelines;
mod vertices;
mod view;

pub use pz_render_shared::gpu::{AdapterPreference, GpuContext, GpuError};
pub use renderer::TileRenderer;
pub use view::{VanillaView, create_painter, create_view};
