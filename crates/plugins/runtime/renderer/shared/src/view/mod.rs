//! The interface between a program that shows the world (the window client, the offscreen harness) and a view that draws it.
//!
//! A view is created from a GPU device ([`GpuContext`](crate::gpu::GpuContext)) and an install, and draws the world a
//! [`WorldView`](pz_world::WorldView) holds, as a [`ViewDescription`] says, into a [`RenderTarget`]:
//!
//! ```text
//! let mut view = create_view(&context, &install)?;              // one factory per view crate (vanilla, later enhanced)
//! for area in description.areas_needed() { world.ensure_area(area); }   // the world's owner loads; reading never loads
//! view.draw(&description, &world, RenderTarget::Texture(&texture))?;
//! ```
//!
//! - [`ViewDescription`]: what to draw: the camera, zoom, the local player the picture is for, the target size.
//! - [`RenderTarget`]: where: a texture the caller owns (no copy to the CPU) or a [`Picture`](crate::output::Picture).
//! - [`RenderView`]: the trait a view implements. The CPU half of a picture, [`FrameMaker`], is shared by every view.
//!
//! Scene files and shots stay in the offscreen harness: a client holds a `Box<dyn RenderView>` and these types only.

mod description;
mod frame_maker;
mod painter;
mod target;
mod traits;

pub use description::{Lighting, NO_CHARACTER, ViewDescription, ViewStart};
pub use frame_maker::FrameMaker;
pub use painter::{
	CANVAS_DEPTH_FORMAT, CANVAS_FORMAT, CANVAS_LAYERS, PixelRegion, WorldPainter,
	canvas_colour_view, canvas_depth_description, canvas_description, canvas_floor_view,
	canvas_late_colour_view, canvas_late_depth_view, canvas_outline_view, make_canvas_textures,
};
pub use target::RenderTarget;
pub use traits::{RenderError, RenderView};
