//! Drawing the world picture once and showing parts of it: the GPU half of a scrolling picture.
//!
//! A program that moves the camera in whole pixels does not redraw the sprites for every step. It has a view draw the world picture
//! of a rectangle larger than the window into a canvas texture ([`WorldPainter::paint`], on any thread), and for every step copies the
//! window's part of the canvas through the final pass ([`WorldPainter::show`]).

use crate::frame::Frame;
use crate::rules::RenderRules;

use super::RenderError;

/// The format of canvases and of the pictures they are shown in.
pub const CANVAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The description of a canvas texture of `size` pixels.
pub fn canvas_description(size: (u32, u32)) -> wgpu::TextureDescriptor<'static> {
	wgpu::TextureDescriptor {
		label: Some("world canvas"),
		size: wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: 1,
		},
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: CANVAS_FORMAT,
		usage: wgpu::TextureUsages::RENDER_ATTACHMENT
			| wgpu::TextureUsages::TEXTURE_BINDING
			| wgpu::TextureUsages::COPY_SRC
			| wgpu::TextureUsages::COPY_DST,
		view_formats: &[],
	}
}

/// A rectangle of a canvas, in pixels from its top-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelRegion {
	pub x: u32,
	pub y: u32,
	pub width: u32,
	pub height: u32,
}

/// The GPU half of a view for a program that scrolls a cached world picture. It may be used from several threads: one draws
/// canvases, another shows them.
pub trait WorldPainter: Send + Sync {
	/// Draws the world pass of `frame` into `canvas` (made from [`canvas_description`], as large as the frame). Frames made with a
	/// persistent atlas must be painted in the order they were made.
	fn paint(
		&self,
		frame: &Frame,
		canvas: &wgpu::Texture,
	) -> Result<(), RenderError>;

	/// Makes `canvas` the picture `previous` holds with the part inside `region` drawn again: the pixels outside it are copied from
	/// `previous`, the region is cleared and `frame` is drawn in it. `frame` holds the sprites of the new picture that meet the region, in
	/// drawing order, made with the depth references `previous` was drawn with; `previous` and `canvas` are as large as the frame. The depth
	/// and stencil buffer the painter keeps must still be the one the last [`WorldPainter::paint`] or [`WorldPainter::repaint`] left, which
	/// is that of `previous` when the canvases are painted in the order they were made. A painter that cannot says so with an error and the
	/// caller paints the whole picture.
	fn repaint(
		&self,
		_frame: &Frame,
		_previous: &wgpu::Texture,
		_canvas: &wgpu::Texture,
		_region: PixelRegion,
	) -> Result<(), RenderError> {
		Err(RenderError("this painter cannot redraw a region".to_owned()))
	}

	/// Puts the part of `canvas` that starts at `origin` and is `picture` pixels large through the final pass into `target`
	/// (`window` pixels, `CANVAS_FORMAT`, `RENDER_ATTACHMENT`). The picture is the world picture of the window: its size is the window's
	/// times the zoom.
	fn show(
		&self,
		canvas: &wgpu::Texture,
		origin: (u32, u32),
		picture: (u32, u32),
		window: (u32, u32),
		rules: &RenderRules,
		target: &wgpu::Texture,
	);

	/// Starts or stops timing the final pass on the GPU with timestamp queries (a no-op when the device has none).
	fn measure_gpu_time(
		&self,
		_on: bool,
	) {
	}

	/// The GPU time in nanoseconds of the last final pass drawn while measuring; waits for the GPU. `None` without timestamp queries.
	fn last_gpu_nanoseconds(&self) -> Option<u64> {
		None
	}
}
