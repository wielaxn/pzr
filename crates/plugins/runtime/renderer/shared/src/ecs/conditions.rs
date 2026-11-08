//! When the optional systems of a picture run. A condition is read once at the start of its stage.

use pz_entities::Resources;

use crate::ecs::handoffs::{CanvasVerdict, Verdict};
use crate::ecs::resources::gpu::{Gpu, ShowRequest};
use crate::ecs::resources::request::RenderRequest;
use crate::types::picture_request::PictureKind;

/// The request is for a canvas change, or for a canvas that must agree with the exact picture of the window: the picture is compared
/// with the canvas.
pub fn asks_about_a_canvas(resources: &Resources) -> bool {
	resources.read::<RenderRequest>().is_some_and(|request| {
		matches!(
			request.current().kind,
			PictureKind::Change { .. }
				| PictureKind::Canvas {
					must_match: Some(_),
					..
				}
		)
	})
}

/// The request is for the question whether the held canvas is exact.
pub fn asks_whether_the_canvas_is_exact(resources: &Resources) -> bool {
	resources
		.read::<RenderRequest>()
		.is_some_and(|request| matches!(request.current().kind, PictureKind::Scene { .. }))
}

/// The host has given the app a GPU: canvases are drawn here and held.
pub fn has_gpu(resources: &Resources) -> bool {
	resources.read::<Gpu>().is_some_and(|gpu| gpu.device.is_some())
}

/// A canvas is waiting to be put on the window.
pub fn has_show_request(resources: &Resources) -> bool {
	resources.read::<ShowRequest>().is_some_and(|request| request.is_waiting())
}

/// A canvas is drawn on the GPU: a whole one, or the held one with a part drawn again.
pub fn draws_a_canvas(resources: &Resources) -> bool {
	has_gpu(resources)
		&& draws_sprites(resources)
		&& is_kind(resources, |kind| {
			matches!(kind, PictureKind::Canvas { .. } | PictureKind::Change { .. })
		})
}

fn is_kind(
	resources: &Resources,
	test: impl Fn(&PictureKind) -> bool,
) -> bool {
	resources.read::<RenderRequest>().is_some_and(|request| test(&request.current().kind))
}

/// Sprites are drawn for this picture: any kind but the map alone, and for a canvas change only when a part of it is to be drawn again.
pub fn draws_sprites(resources: &Resources) -> bool {
	let Some(request) = resources.read::<RenderRequest>() else {
		return false;
	};
	match request.current().kind {
		PictureKind::Map
		| PictureKind::Plan
		| PictureKind::Scene {
			..
		} => false,
		PictureKind::Frame => true,
		PictureKind::Canvas {
			..
		} => resources
			.handoff::<CanvasVerdict>()
			.is_none_or(|verdict| verdict.0 != Verdict::Disagrees),
		PictureKind::Change {
			..
		} => resources
			.handoff::<CanvasVerdict>()
			.is_some_and(|verdict| matches!(verdict.0, Verdict::Redraw(_))),
	}
}
