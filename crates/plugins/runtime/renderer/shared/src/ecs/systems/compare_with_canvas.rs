//! Check: whether the canvas can show this picture, and by drawing a part again or only whole.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{CanvasVerdict, PlacedSprites, SpriteMap, SpriteOrder, Verdict};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::{PictureMap, depth_keys_fit, region_in_canvas};
use crate::types::canvas::ExactPicture;
use crate::types::picture_request::PictureKind;

/// For a canvas change: which part of the canvas changed, and, when the window's exact picture is given, whether that part is small
/// enough to be worth drawing again and whether doing so gives the exact picture of the window. For a
/// larger canvas that is to stand in for the window's picture: whether its sprites in the window are the exact picture's. The depth
/// references of the canvas stay, so what is not drawn again stays right.
pub fn compare_with_canvas(
	map: In<SpriteMap>,
	placed: In<PlacedSprites>,
	order: In<SpriteOrder>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut verdict: Out<CanvasVerdict>,
) {
	match &request.current().kind {
		PictureKind::Change {
			previous,
			must_match,
		} => {
			verdict.0 = map.with(|map| {
				let ordered: Vec<_> = order.0.iter().map(|&at| &placed.sprites[at]).collect();
				judge_change(previous, map, &ordered, must_match.as_deref(), &context)
			});
		}
		PictureKind::Canvas {
			must_match: Some(exact),
			..
		} => {
			verdict.0 = map.with(|map| judge_larger_canvas(map, exact, &context));
		}
		_ => {}
	}
}

fn judge_change(
	previous: &PictureMap,
	map: &PictureMap,
	ordered: &[&crate::frame::PlacedSprite],
	exact: Option<&ExactPicture>,
	context: &RenderContext,
) -> Verdict {
	let Some(region) = previous.changed_region(map) else {
		return Verdict::Unchanged;
	};
	let fits = depth_keys_fit(ordered, map.references)
		&& exact.is_none_or(|exact| {
			region_in_canvas(&region, &previous.area).is_some()
				&& agrees_with_window(map, exact, context)
		});
	if fits {
		Verdict::Redraw(region)
	} else {
		Verdict::DrawWhole
	}
}

fn judge_larger_canvas(
	map: &PictureMap,
	exact: &ExactPicture,
	context: &RenderContext,
) -> Verdict {
	if map.area == exact.window || agrees_with_window(map, exact, context) {
		Verdict::DrawEverything
	} else {
		Verdict::Disagrees
	}
}

fn agrees_with_window(
	map: &PictureMap,
	exact: &ExactPicture,
	context: &RenderContext,
) -> bool {
	map.same_in_window(&exact.map, &exact.window, &context.rules)
}
