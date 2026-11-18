//! Drawing the world picture once and showing parts of it: the GPU half of a scrolling picture.
//!
//! A program that moves the camera in whole pixels does not redraw the sprites for every step. It has a view draw the world picture
//! of a rectangle larger than the window into a canvas texture ([`WorldPainter::paint`], on any thread), and for every step copies the
//! window's part of the canvas through the final pass ([`WorldPainter::show`]).

use crate::ecs::resources::gpu::Show;
use crate::frame::Frame;
use crate::types::canvas_textures::CanvasTextures;

use super::RenderError;

/// The format of canvases and of the pictures they are shown in.
pub const CANVAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The format of the depth and stencil buffer of a canvas.
pub const CANVAS_DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

/// The layers of a canvas texture: the world picture, then the picture of what the floors the vision polygon darkens contributed to it. A host that
/// shows the canvas puts the polygon over the world picture with it ([`WorldPainter::show`]), so the canvas itself holds no polygon. The two layers
/// after them belong to the late sprites that cover a pixel: their colour (premultiplied, blended in drawing order) and the depth of the last of
/// them (24 bits in the three colour channels), which a body drawn over the canvas later meets ([`canvas_late_colour_view`]). The last layer holds the silhouettes of
/// the objects with an outline: the colour each is drawn in and a mark (`silhouette_mark`) in the alpha, which the window thickens into the outline
/// ([`canvas_outline_view`]).
pub const CANVAS_LAYERS: u32 = 5;

const FLOOR_LAYER: u32 = 1;
const LATE_COLOUR_LAYER: u32 = 2;
const LATE_DEPTH_LAYER: u32 = 3;
const OUTLINE_LAYER: u32 = 4;

/// The description of a canvas texture of `size` pixels.
pub fn canvas_description(size: (u32, u32)) -> wgpu::TextureDescriptor<'static> {
	wgpu::TextureDescriptor {
		label: Some("world canvas"),
		size: wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: CANVAS_LAYERS,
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

/// The description of the depth and stencil buffer of a canvas of `size` pixels: the world pass draws into it, a body shown over the canvas reads
/// it, and a canvas made from this one by drawing a part again copies it.
pub fn canvas_depth_description(size: (u32, u32)) -> wgpu::TextureDescriptor<'static> {
	wgpu::TextureDescriptor {
		label: Some("world canvas depth"),
		size: wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: 1,
		},
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: CANVAS_DEPTH_FORMAT,
		usage: wgpu::TextureUsages::RENDER_ATTACHMENT
			| wgpu::TextureUsages::TEXTURE_BINDING
			| wgpu::TextureUsages::COPY_SRC
			| wgpu::TextureUsages::COPY_DST,
		view_formats: &[],
	}
}

/// The two textures of a new canvas of `size` pixels: the colour layers and the depth and stencil buffer.
pub fn make_canvas_textures(
	device: &wgpu::Device,
	size: (u32, u32),
) -> (wgpu::Texture, wgpu::Texture) {
	(
		device.create_texture(&canvas_description(size)),
		device.create_texture(&canvas_depth_description(size)),
	)
}

/// The view of one layer of a canvas texture, as a plain picture.
fn canvas_layer(
	canvas: &wgpu::Texture,
	layer: u32,
) -> wgpu::TextureView {
	canvas.create_view(&wgpu::TextureViewDescriptor {
		dimension: Some(wgpu::TextureViewDimension::D2),
		base_array_layer: layer,
		array_layer_count: Some(1),
		..Default::default()
	})
}

/// The world picture of a canvas texture.
pub fn canvas_colour_view(canvas: &wgpu::Texture) -> wgpu::TextureView {
	canvas_layer(canvas, 0)
}

/// The picture of what the floors the polygon darkens contributed to the world picture of a canvas texture.
pub fn canvas_floor_view(canvas: &wgpu::Texture) -> wgpu::TextureView {
	canvas_layer(canvas, FLOOR_LAYER)
}

/// The picture of the late sprites that cover a pixel of a canvas texture, premultiplied by their alpha: nothing where none covers it.
pub fn canvas_late_colour_view(canvas: &wgpu::Texture) -> wgpu::TextureView {
	canvas_layer(canvas, LATE_COLOUR_LAYER)
}

/// The depth of the last late sprite that covers a pixel of a canvas texture, as a 24-bit number in the red, green and blue channels (the far plane
/// where none covers it).
pub fn canvas_late_depth_view(canvas: &wgpu::Texture) -> wgpu::TextureView {
	canvas_layer(canvas, LATE_DEPTH_LAYER)
}

/// The silhouettes of the objects with an outline in a canvas texture: the drawn colour of the outline and its mark in the alpha, nothing where no such object is.
pub fn canvas_outline_view(canvas: &wgpu::Texture) -> wgpu::TextureView {
	canvas_layer(canvas, OUTLINE_LAYER)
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
	/// Draws the world pass of `frame` into `canvas` (its colour layers made from [`canvas_description`], its depth from
	/// [`canvas_depth_description`], both as large as the frame). Frames made with a persistent atlas must be painted in the order they were made.
	fn paint(
		&self,
		frame: &Frame,
		canvas: CanvasTextures<'_>,
	) -> Result<(), RenderError>;

	/// Makes `canvas` the picture `previous` holds with the part inside `region` drawn again: the pixels and the depth outside it are copied from
	/// `previous`, the region is cleared and `frame` is drawn in it. `frame` holds the sprites of the new picture that meet the region, in
	/// drawing order, made with the depth references `previous` was drawn with; `previous` and `canvas` are as large as the frame. A painter that
	/// cannot says so with an error and the caller paints the whole picture.
	fn repaint(
		&self,
		_frame: &Frame,
		_previous: CanvasTextures<'_>,
		_canvas: CanvasTextures<'_>,
		_region: PixelRegion,
	) -> Result<(), RenderError> {
		Err(RenderError("this painter cannot redraw a region".to_owned()))
	}

	/// Puts the part of the canvas of `show` through the final pass into its target. The vision polygon of the show is laid first: the floors the
	/// canvas holds in the part lose its share of their colour. Then the bodies of the show are drawn over the part (the canvas leaves them out),
	/// each tested against the depth of the canvas's own sprites, so a sprite nearer than the body hides it as it does in the canvas; the polygon
	/// does not touch them.
	fn show(
		&self,
		show: &Show,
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
