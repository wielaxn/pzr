//! Where a view draws.

use crate::output::Picture;

/// The place a picture goes.
pub enum RenderTarget<'a> {
	/// A texture the caller owns, as large as the description's target size. Its format is `Rgba8Unorm` and its usage includes
	/// `RENDER_ATTACHMENT`; the caller adds what it does with the picture afterwards (`TEXTURE_BINDING` to show it, `COPY_SRC` to
	/// read it). Nothing is copied to the CPU.
	Texture(&'a wgpu::Texture),
	/// A picture in CPU memory: the harness path, which writes files and measures pixels. The view replaces its content.
	Picture(&'a mut Picture),
}
