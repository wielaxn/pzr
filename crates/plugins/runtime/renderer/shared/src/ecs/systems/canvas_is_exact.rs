//! Check: whether the held canvas still holds exactly the sprites an exact picture of the window's camera would hold.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{SceneVerdict, SpriteMap};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::held::HeldSlot;
use crate::ecs::resources::request::RenderRequest;
use crate::types::picture_request::PictureKind;

/// The canvas must cover the window and agree with the exact picture on every sprite that reaches it (`PictureMap::same_in_window`).
pub fn canvas_is_exact(
	map: In<SpriteMap>,
	request: Res<RenderRequest>,
	held: Res<HeldSlot>,
	context: Res<RenderContext>,
	mut verdict: Out<SceneVerdict>,
) {
	let PictureKind::Scene {
		window,
	} = &request.current().kind
	else {
		return;
	};
	verdict.0 = held.held.as_ref().is_some_and(|held| {
		held.canvas.area.contains(window)
			&& map.with(|exact| held.map.same_in_window(exact, window, &context.rules))
	});
}
