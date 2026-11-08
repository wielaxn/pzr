//! The app of the Compose stage, with the device it draws on.

use pz_entities::Runner;
use pz_render_shared::gpu::GpuContext;

/// The renderer's compose app, ticked on the thread that owns the swapchain, and the GPU it draws on.
pub struct Composer {
	pub runner: Runner,
	pub context: GpuContext,
}
