//! The GPU the canvas systems draw on, and the request to show a canvas.

use std::sync::{Arc, Mutex};

use crate::aim_marker::MarkerDraw;
use crate::gpu::GpuContext;
use crate::rules::RenderRules;
use crate::view::WorldPainter;

/// The device of the view. The program that opens the GPU fills it; without it the canvas systems do not run and the app makes frames
/// and maps only.
#[derive(Default)]
pub struct Gpu {
	pub device: Option<PaintDevice>,
}

/// A GPU context, and the GPU half of a view that draws through the [`WorldPainter`] seam. A view whose passes are systems of its own
/// (the vanilla view) needs no painter.
#[derive(Clone)]
pub struct PaintDevice {
	pub context: GpuContext,
	pub painter: Option<Arc<dyn WorldPainter>>,
}

impl PaintDevice {
	/// The painter of a view that draws through one. Panics for a view that has passes of its own: those replace the systems that call it.
	pub fn painter(&self) -> &dyn WorldPainter {
		self.painter.as_deref().expect("a view without pass systems gives a painter")
	}
}

/// The part of a canvas to put through the final pass into a texture.
pub struct Show {
	pub canvas: wgpu::Texture,
	/// Where the picture starts in the canvas, in pixels.
	pub origin: (u32, u32),
	/// The size of the world picture of the window in the canvas.
	pub picture: (u32, u32),
	pub window: (u32, u32),
	pub rules: RenderRules,
	pub target: wgpu::Texture,
	/// The aim marker laid on the picture after the final pass (empty when the player does not aim), in drawing order.
	pub marker: Vec<MarkerDraw>,
}

/// What the Compose stage puts on the target next. The host puts a request in before it ticks; the system that draws it takes it out.
#[derive(Default)]
pub struct ShowRequest {
	next: Mutex<Option<Show>>,
}

impl ShowRequest {
	/// Asks for this part of a canvas to be shown on the next tick.
	pub fn put(
		&self,
		show: Show,
	) {
		*self.next.lock().expect("one thread at a time") = Some(show);
	}

	/// Takes the request out, once.
	pub fn take(&self) -> Option<Show> {
		self.next.lock().expect("one thread at a time").take()
	}

	/// Whether a canvas waits to be shown.
	pub fn is_waiting(&self) -> bool {
		self.next.lock().expect("one thread at a time").is_some()
	}
}

impl Show {
	/// Puts the part of the canvas through the final pass into the target with this painter.
	pub fn draw_with(
		&self,
		painter: &dyn WorldPainter,
	) {
		painter.show(
			&self.canvas,
			self.origin,
			self.picture,
			self.window,
			&self.rules,
			&self.target,
		);
	}
}
