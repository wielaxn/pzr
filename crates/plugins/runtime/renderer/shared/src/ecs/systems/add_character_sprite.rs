//! Plan: the placeholder character joins the sprites of the squares, last, so it is the last ordinary sprite of its level.

use pz_entities::{In, Out};

use crate::ecs::handoffs::{BodyFootprintSprite, PlacedSprites, PlaceholderCharacter, TileSprites};

/// The sprites of the squares, then the character's capsule or the footprint of its 3D body (if any). Ordering puts the ordinary sprites of a level before its late pass, so
/// the translucent objects (trees, windows) are still tested against the character's depth.
pub fn add_character_sprite(
	tiles: In<TileSprites>,
	character: In<PlaceholderCharacter>,
	footprint: In<BodyFootprintSprite>,
	mut placed: Out<PlacedSprites>,
) {
	let mut sprites = tiles.take();
	sprites.sprites.extend(character.0.iter().cloned());
	sprites.sprites.extend(footprint.0.iter().cloned());
	*placed = sprites;
}
