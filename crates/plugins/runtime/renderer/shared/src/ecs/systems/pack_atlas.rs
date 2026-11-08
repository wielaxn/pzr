//! Canvas: a place in the atlas for every sprite drawn.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{AtlasPlaced, PlacedSprites, SpritesToDraw};
use crate::ecs::resources::atlas::CanvasAtlas;
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::output::PictureOutput;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::{AtlasSource, DepthRules, pack_sprites};
use crate::types::picture_request::PictureKind;
use crate::types::picture_result::PictureResult;

/// Packs the sprites into a new atlas (a frame with an atlas of its own) or into the atlas that lasts, which then gets only the sprites it
/// does not hold yet. A picture whose sprites do not fit ends in an error result.
pub fn pack_atlas(
	to_draw: In<SpritesToDraw>,
	placed: In<PlacedSprites>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut canvas: ResMut<CanvasAtlas>,
	mut output: ResMut<PictureOutput>,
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
	match pack_sprites(&sprites, &DepthRules::of(&context.rules), source) {
		Ok(packing) => packed.put(packing),
		Err(error) => output.put(PictureResult::Failed(error.to_string())),
	}
}
