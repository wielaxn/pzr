//! The isometric view that reproduces the vanilla look; the parity target.
//!
//! This is the GPU half of the renderer: it draws the [`pz_render_shared::frame::Frame`] a shot describes and
//! reads the picture back, with no window ([`GpuContext`] opens a device without a surface). The scene,
//! projection, sprites and sidecar are in `pz-render-shared`.
//!
//! - [`device`]: the GPU device, hardware or software.
//! - [`renderer`]: the pipelines and the draw of one frame: the world pass, then the final pass.

mod block_on;
pub mod device;
mod final_pass;
pub mod renderer;
mod targets;
mod tile_pipelines;
mod vertices;

pub use device::{AdapterPreference, GpuContext, GpuError};
pub use renderer::TileRenderer;
