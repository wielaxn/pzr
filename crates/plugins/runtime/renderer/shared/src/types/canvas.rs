//! A canvas: a world picture of a rectangle larger than the window, drawn once, from which the window's part is shown for every camera step.

use std::sync::Arc;

use crate::frame::{PictureMap, WorldRect};
use crate::stopwatch::Stopwatch;
use crate::types::canvas_depth::CanvasDepth;
use crate::view::PixelRegion;

/// A world picture of a rectangle of the world, drawn and ready to be shown from.
#[derive(Clone)]
pub struct Canvas {
	/// Counts the canvases drawn, so the main thread can tell a new one from the one it shows.
	pub number: u64,
	pub texture: wgpu::Texture,
	/// The depth of the canvas's sprites, which a body shown over the canvas meets.
	pub depth: Arc<CanvasDepth>,
	/// Where the canvas lies in the world (zoom-1 pixels).
	pub area: WorldRect,
	/// Drawn whole, not made from the held canvas by drawing again the part that changed.
	pub whole: bool,
}

/// The picture a window shows, as an exact picture of its camera would be made: what a canvas must agree with to stand in for it.
#[derive(Debug, Clone)]
pub struct ExactPicture {
	/// The window's rectangle of the world.
	pub window: WorldRect,
	pub map: PictureMap,
}

/// The canvas the scene keeps, with the map of the sprites it holds.
#[derive(Clone)]
pub struct HeldCanvas {
	pub canvas: Canvas,
	pub map: Arc<PictureMap>,
}

/// What the world pass does to the texture of a new canvas.
pub enum CanvasWork {
	/// Draw the whole frame.
	Whole,
	/// Copy the pixels and the depth outside the region from the canvas held, clear the region and draw the frame in it.
	Region {
		previous: wgpu::Texture,
		previous_depth: wgpu::Texture,
		region: PixelRegion,
	},
}

/// A canvas texture made for a picture, waiting for the world pass.
pub struct CanvasJob {
	pub texture: wgpu::Texture,
	/// The depth and stencil buffer the canvas is drawn with, as large as the texture.
	pub depth: wgpu::Texture,
	pub area: WorldRect,
	pub work: CanvasWork,
	/// Times making the canvas and drawing it.
	pub watch: Stopwatch,
}
