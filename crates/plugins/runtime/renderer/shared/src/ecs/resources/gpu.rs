//! The GPU the canvas systems draw on, and the request to show a canvas.

use std::sync::{Arc, Mutex};

use crate::aim_marker::MarkerDraw;
use crate::gpu::GpuContext;
use crate::rules::RenderRules;
use crate::types::canvas::CanvasOutlines;
use crate::types::canvas_depth::CanvasDepth;
use crate::types::posed_body::PosedBody;
use crate::view::WorldPainter;
use crate::weather::WeatherFrame;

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
	/// The depth of the canvas's sprites and the key it is counted from: what the bodies drawn over the part meet.
	pub depth: Arc<CanvasDepth>,
	/// Where the picture starts in the canvas, in pixels.
	pub origin: (u32, u32),
	/// The size of the world picture of the window in the canvas.
	pub picture: (u32, u32),
	pub window: (u32, u32),
	/// The window pixels the picture sits right of the whole pixel its origin names, when it is zoomed in by a whole number and read by nearest
	/// (`ViewDescription::picture_phase`): each window pixel takes the pixel of the picture that lies under it once the picture is moved by this
	/// much. (0, 0) at zoom 1 and wherever the camera stands on a whole pixel.
	pub phase: (i32, i32),
	pub rules: RenderRules,
	pub target: wgpu::Texture,
	/// The vision polygon cast for the camera of this part, laid over the part's floors before anything is drawn over them (none: no polygon).
	pub polygon: Option<std::sync::Arc<crate::lighting::vision_shadow::VisionShadow>>,
	/// The aim marker laid on the picture after the final pass (empty when the player does not aim), in drawing order.
	pub marker: Vec<MarkerDraw>,
	/// The bodies the picture's canvas leaves out, drawn over the part of the canvas before the final pass, at the places and in the poses of
	/// the pass that shows them (the host's player layer; empty when the canvas holds the body).
	pub bodies: Vec<PosedBody>,
	/// The weather laid over the part before the bodies are drawn: the layers of the climate of this frame over the facts of the canvas (none: clear
	/// weather, or a picture of a scene without weather).
	pub weather: Option<Arc<WeatherFrame>>,
	/// How far the whole picture is moved toward its own luminance after the colour curve, 0 to 1: the climate's desaturation times its daylight strength (`lighting.md`
	/// Li13). 0 for a picture of a scene file (the stock's frames were taken with it held at its natural small value).
	pub season_tint: f32,
	/// What the canvas holds of outlines: when it holds any, the window thickens their silhouettes over the finished picture.
	pub outlines: CanvasOutlines,
	/// The zoom the picture is shown at (the world picture is this many times smaller than the window); the width of an outline follows it.
	pub zoom: f32,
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
		painter.show(self);
	}
}
