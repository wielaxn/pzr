//! The isometric view that reproduces the vanilla look; the parity target.
//!
//! This is the GPU half of the renderer: it draws the [`pz_render_shared::frame::Frame`] a shot describes and
//! draws it into a texture the caller owns, or reads the picture back ([`GpuContext`] opens a device without a surface). The scene,
//! projection, sprites and sidecar are in `pz-render-shared`.
//!
//! - [`create_view`]: the one factory; the view it makes implements `pz_render_shared::view::RenderView`.
//! - [`renderer`]: the pipelines and the draw of one frame: the world pass, then the final pass.
//! - [`ecs`]: the same passes as systems of the renderer's app ([`VanillaScenePlugin`], [`VanillaComposePlugin`]).

#![recursion_limit = "256"]

mod aim_marker_pass;
mod canvas_copy;
mod depth_copy_pass;
pub mod ecs;
mod final_pass;
mod fog_pass;
mod gpu_timer;
pub mod model_pass;
mod outline_layer;
mod outline_pass;
pub mod renderer;
mod shadow_pass;
mod smooth_late_pass;
mod targets;
mod tile_pipelines;
mod vertices;
mod view;
mod vision_polygon_pass;
mod weather_pass;
mod window_part;
mod world_pass;

pub use ecs::resources::final_gpu::FinalGpu;
pub use ecs::resources::world_gpu::WarmedPasses;
pub use ecs::{VanillaComposePlugin, VanillaScenePlugin};
pub use pz_render_shared::gpu::{AdapterPreference, GpuContext, GpuError};
pub use renderer::TileRenderer;
pub use view::{VanillaView, create_frame_maker, create_painter, create_view};
