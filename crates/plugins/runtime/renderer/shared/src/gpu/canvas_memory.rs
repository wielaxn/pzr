//! How the sizes of the persistent atlas and of the canvases are chosen on a GPU.

use super::GpuContext;
use crate::frame::CanvasBudget;

/// How the sizes of the persistent atlas and of the canvases are chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasMemory {
	/// From the GPU's texture limit and the video memory free at start (`CanvasBudget::choose`).
	#[default]
	Auto,
	/// The 8192 squared atlas and half a window of margin, whatever the memory.
	Full,
	/// The 4096 squared atlas and a quarter window of margin.
	Reduced,
}

impl CanvasMemory {
	pub fn parse(text: &str) -> Result<CanvasMemory, String> {
		match text {
			"auto" => Ok(CanvasMemory::Auto),
			"full" => Ok(CanvasMemory::Full),
			"reduced" => Ok(CanvasMemory::Reduced),
			other => Err(format!("--canvas-memory is auto, full or reduced, not {other:?}")),
		}
	}

	/// The budget on this GPU, limited by what its textures allow.
	pub fn budget(
		self,
		context: &GpuContext,
	) -> CanvasBudget {
		match self {
			CanvasMemory::Auto => context.canvas_budget(),
			CanvasMemory::Full => CanvasBudget::FULL.limited_to(context.max_texture_side()),
			CanvasMemory::Reduced => CanvasBudget::REDUCED.limited_to(context.max_texture_side()),
		}
	}
}
