//! What the renderer made, by the kind of picture asked for.

use std::sync::Arc;

use crate::frame::{CanvasChange, CutawayPlan, Frame, FrameStats, MappedFrame, PictureMap};
use crate::stopwatch::Lap;
use crate::types::canvas::{Canvas, ExactPicture};

pub enum PictureResult {
	Frame(Box<(Frame, FrameStats)>),
	Map(PictureMap),
	Plan(Arc<CutawayPlan>),
	Canvas(Box<MappedFrame>),
	Change(CanvasChange),
	/// The exact picture of the window's camera, and whether the held canvas holds it.
	Scene {
		exact: Arc<ExactPicture>,
		holds: bool,
	},
	/// The canvas was drawn on the GPU and is held.
	Painted(Box<PaintedCanvas>),
	/// The canvas would not agree with the exact picture of the window, so nothing was drawn.
	Disagrees,
	/// The picture could not be made.
	Failed(String),
}

/// A canvas drawn by the GPU systems, with what drawing it found.
pub struct PaintedCanvas {
	pub canvas: Canvas,
	pub stats: FrameStats,
	/// The steps of drawing it on the GPU.
	pub steps: Vec<Lap>,
}
