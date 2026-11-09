//! Plan: the invisible sprite that stands for the 3D body in the picture's map.

use pz_entities::{In, Out};

use crate::character_model::footprint_sprite;
use crate::ecs::handoffs::{BodyFootprintSprite, PosedBodies};

/// The footprint of the first posed body, where the body's feet are. The sprite draws nothing; it makes the canvas see the body move.
pub fn place_body_footprint(
	posed: In<PosedBodies>,
	mut sprite: Out<BodyFootprintSprite>,
) {
	sprite.0 = posed.0.first().map(|body| {
		footprint_sprite(&body.footprint, &body.placement, body.own_tile, body.signature)
	});
}
