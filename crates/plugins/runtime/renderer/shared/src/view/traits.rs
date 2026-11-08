//! The trait a view implements.

use std::fmt;

use super::{FrameMaker, RenderTarget, ViewDescription};
use crate::ecs::SharedWorld;
use crate::frame::{Frame, FrameStats};

/// Why a picture could not be drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderError(pub String);

impl fmt::Display for RenderError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for RenderError {}

/// A way of drawing the world. Vanilla reproduces the stock look; the enhanced view will draw something else from the same
/// description.
pub trait RenderView {
	/// The view's name, for logs and the `--renderer` option.
	fn name(&self) -> &'static str;

	/// The CPU half of a picture: squares and sprites to a [`Frame`]. Every view shares it.
	fn frame_maker(&mut self) -> &mut FrameMaker;

	/// The GPU half: draws a frame into the target. A texture target is drawn into without a copy to the CPU.
	fn draw_frame(
		&mut self,
		frame: &Frame,
		target: RenderTarget<'_>,
	) -> Result<(), RenderError>;

	/// Draws the world as the description says. The areas the description needs must be loaded: a square of a chunk that is not
	/// loaded is not drawn.
	fn draw(
		&mut self,
		view: &ViewDescription,
		world: &SharedWorld,
		target: RenderTarget<'_>,
	) -> Result<FrameStats, RenderError> {
		let (frame, stats) = self.frame_maker().make(view, world)?;
		self.draw_frame(&frame, target)?;
		Ok(stats)
	}
}
