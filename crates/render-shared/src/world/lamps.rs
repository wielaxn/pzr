//! Lit light switches (spec render.light.switch.001, `spec/render/lighting.md` Li7).
//!
//! A light switch that is on and has power draws the sprite of the same tileset named with `on_` before the tile
//! number over its own. At the start of a default world the grid power is on and the outdoor wall lamps are on; the
//! state of the indoor switches is drawn per run by the original and is not reproduced, so they stay off. Street
//! lights are lit at night only (night is not measured, R-night).

use pz_data::maps::objects::{MapObject, ObjectKind, TileSprites};

/// Li7: the tilesets whose switches are on at the start of a world (70 of 70 observed in the oracle's listings).
const OUTDOOR_LAMP_TILESET_PREFIX: &str = "lighting_outdoor";
/// Li7: the tile property of a street light.
const STREET_LIGHT_PROPERTY: &str = "streetlight";
const ON_MARK: &str = "on_";

/// `lighting_outdoor_01_41` becomes `lighting_outdoor_01_on_41`.
pub fn on_sprite_name(sprite: &str) -> Option<String> {
	let (tileset, number) = sprite.rsplit_once('_')?;
	Some(format!("{tileset}_{ON_MARK}{number}"))
}

/// The name of the sprite an object draws over its own when it is a lit lamp, `None` when it draws nothing extra.
pub fn lit_lamp_overlay(sprites: &TileSprites, object: &MapObject) -> Option<String> {
	if object.kind != ObjectKind::LightSwitch {
		return None;
	}
	let name = sprites.name(object.visible_sprite());
	if !name.starts_with(OUTDOOR_LAMP_TILESET_PREFIX) {
		return None;
	}
	if sprites
		.sprite(object.visible_sprite())
		.property(STREET_LIGHT_PROPERTY)
		.is_some()
	{
		return None;
	}
	let overlay = on_sprite_name(name)?;
	sprites.key(&overlay).map(|_| overlay)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_on_sprite_has_on_before_the_tile_number() {
		assert_eq!(
			on_sprite_name("lighting_outdoor_01_41").as_deref(),
			Some("lighting_outdoor_01_on_41")
		);
		assert_eq!(on_sprite_name("nounderscore"), None);
	}
}
