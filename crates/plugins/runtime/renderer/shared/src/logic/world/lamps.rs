//! Lit light switches (spec render.light.switch.001, `spec/render/lighting.md` Li7).
//!
//! A light switch that is on and has power draws the sprite of the same tileset named with `on_` before the tile
//! number over its own. Whether it is on is the world's `object_state`: at the start of a default world the grid power is on
//! and the outdoor wall lamps are on; the state of the indoor switches is drawn per run by the original and is not
//! reproduced, so they start off. Street lights are lit at night only (night is not measured, R-night).

use pz_world::{ObjectKind, ObjectState, SpriteId, TileCatalog};

const ON_MARK: &str = "on_";

/// `lighting_outdoor_01_41` becomes `lighting_outdoor_01_on_41`.
pub fn on_sprite_name(sprite: &str) -> Option<String> {
	let (tileset, number) = sprite.rsplit_once('_')?;
	Some(format!("{tileset}_{ON_MARK}{number}"))
}

/// The name of the sprite an object of `kind` showing the sprite `shown` draws over its own when its switch is on (the world says so:
/// `state`, whose starting value for outdoor lamps is Li7), `None` when it draws nothing extra: not a switch, a switch that is off, or
/// a switch whose tileset has no picture of it lit.
pub fn lit_lamp_overlay(
	tiles: &TileCatalog,
	kind: ObjectKind,
	shown: SpriteId,
	state: ObjectState,
) -> Option<String> {
	if kind != ObjectKind::LightSwitch
		|| state
			!= (ObjectState::LightSwitch {
				on: true,
			}) {
		return None;
	}
	let overlay = on_sprite_name(tiles.name(shown))?;
	tiles.id(&overlay).map(|_| overlay)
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
