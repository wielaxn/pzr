//! Canvas: a place in the atlas for every sprite drawn.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{AtlasPlaced, PlacedSprites, SpritesToDraw};
use crate::ecs::resources::atlas::CanvasAtlas;
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::{AtlasSource, DepthRules, pack_sprites};
use crate::types::picture_request::PictureKind;

/// Packs the sprites into a new atlas (a frame with an atlas of its own) or into the atlas that lasts, which then gets only the sprites it
/// does not hold yet. A picture whose sprites do not fit one atlas gets several, one for each run of draws.
pub fn pack_atlas(
	to_draw: In<SpritesToDraw>,
	placed: In<PlacedSprites>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut canvas: ResMut<CanvasAtlas>,
	packed: Out<AtlasPlaced>,
) {
	let sprites: Vec<_> = to_draw.0.iter().map(|&at| &placed.sprites[at]).collect();
	let source = match request.current().kind {
		PictureKind::Frame => AtlasSource::PerFrame,
		PictureKind::Map
		| PictureKind::Plan
		| PictureKind::Scene {
			..
		}
		| PictureKind::Canvas {
			..
		}
		| PictureKind::Change {
			..
		} => AtlasSource::Persistent(&mut canvas.0),
	};
	packed.put(pack_sprites(&sprites, &DepthRules::of(&context.rules), source));
}
