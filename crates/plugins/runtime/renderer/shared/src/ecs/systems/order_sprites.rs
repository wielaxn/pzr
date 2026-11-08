//! Plan: the order the sprites are drawn in.

use pz_entities::{In, Out};

use crate::ecs::handoffs::{PlacedSprites, SpriteOrder};
use crate::frame::pass_order_of;

/// Levels from the bottom up; within a level the ordinary sprites, then each later pass in its own square order.
pub fn order_sprites(
	placed: In<PlacedSprites>,
	mut order: Out<SpriteOrder>,
) {
	order.0 = pass_order_of(&placed.sprites);
}
