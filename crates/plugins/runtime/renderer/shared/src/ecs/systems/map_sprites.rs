//! Plan: the map of the picture's sprites.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{PlacedSprites, Setup, SpriteMap, SpriteOrder};
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::picture_map;
use crate::types::picture_request::PictureKind;

/// The sprites in drawing order as they lie in the world, with the depth references the picture is drawn with: its own, or those of
/// the canvas it is to match.
pub fn map_sprites(
	placed: In<PlacedSprites>,
	order: In<SpriteOrder>,
	setup: In<Setup>,
	request: Res<RenderRequest>,
	mut times: ResMut<PhaseTimes>,
	map: Out<SpriteMap>,
) {
	let ordered: Vec<_> = order.0.iter().map(|&at| &placed.sprites[at]).collect();
	let mut made = picture_map(&setup.value().world_camera, &ordered);
	match &request.current().kind {
		PictureKind::Canvas {
			references: Some(references),
			..
		} => {
			// Only the northmost row is taken over: the canvas holds sprites north of the exact picture's smallest key, which would
			// count below zero and lose their depth order.
			made.references.northmost_row = references.northmost_row;
		}
		PictureKind::Change {
			previous,
			..
		} => made.references = previous.references,
		PictureKind::Frame
		| PictureKind::Map
		| PictureKind::Plan
		| PictureKind::Scene {
			..
		}
		| PictureKind::Canvas {
			..
		} => {}
	}
	times.0.lap("order");
	map.put(made);
}
