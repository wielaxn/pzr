//! Canvas: the sprites this picture draws.

use pz_entities::{In, Out};

use crate::ecs::handoffs::{
	CanvasVerdict, PlacedSprites, SpriteMap, SpriteOrder, SpritesToDraw, Verdict,
};
use crate::frame::{WorldRect, sprite_meets};

/// All the sprites in drawing order, or, when only a part of the canvas is drawn again, those that share a pixel with it.
pub fn choose_sprites_to_draw(
	placed: In<PlacedSprites>,
	order: In<SpriteOrder>,
	map: In<SpriteMap>,
	verdict: In<CanvasVerdict>,
	mut chosen: Out<SpritesToDraw>,
) {
	match &verdict.0 {
		Verdict::Redraw(region) => {
			let in_canvas = map.with(|map| WorldRect {
				left: region.left - map.area.left,
				top: region.top - map.area.top,
				width: region.width,
				height: region.height,
			});
			chosen.0.extend(
				order
					.0
					.iter()
					.copied()
					.filter(|&at| sprite_meets(&placed.sprites[at].rect, &in_canvas)),
			);
		}
		_ => chosen.0.extend(order.0.iter().copied()),
	}
}
