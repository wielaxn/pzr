//! Lit light switches (spec render.light.switch.001, `spec/render/lighting.md` Li7, `lighting-switches.md` LS-S5, LS-S6).
//!
//! A lamp that is on and has power, and a room switch that is off while power reaches it (LS-S6), draw the sprite of the same tileset named with `on_` before the tile
//! number over their own. Whether it is on is the world's `object_state`: every lamp (a switch whose tile has light data) starts on;
//! it has power when a building square lies within one square of it. Street lights are lit at night only (not drawn yet).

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
	has_power: bool,
) -> Option<String> {
	let sprite = tiles.sprite(shown)?;
	if kind != ObjectKind::LightSwitch || !has_power {
		return None;
	}
	let is_on = matches!(
		state,
		ObjectState::LightSwitch {
			on: true
		}
	);
	let shows_picture = if is_room_switch(sprite) {
		!is_on
	} else {
		is_on && sprite.property("streetlight").is_none()
	};
	if !shows_picture {
		return None;
	}
	let overlay = on_sprite_name(tiles.name(shown))?;
	tiles.id(&overlay).map(|_| overlay)
}

/// A switch whose tile gives no light of its own switches the light of its room (LS-S2); its own picture shows the opposite way (LS-S6).
fn is_room_switch(sprite: &pz_data_tiles::Sprite) -> bool {
	sprite.property("lightR").is_none()
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_world::fake::flat_catalog;

	#[test]
	fn the_on_sprite_has_on_before_the_tile_number() {
		assert_eq!(
			on_sprite_name("lighting_outdoor_01_41").as_deref(),
			Some("lighting_outdoor_01_on_41")
		);
		assert_eq!(on_sprite_name("nounderscore"), None);
	}

	#[test]
	fn a_lamp_that_is_on_and_has_power_draws_its_lit_picture_and_otherwise_none() {
		let tiles = flat_catalog(&[
			("lighting_outdoor_01_41", &[], &["lightR"]),
			("lighting_outdoor_01_on_41", &[], &[]),
			("lighting_outdoor_01_5", &[], &["lightR", "streetlight"]),
			("lighting_outdoor_01_on_5", &[], &[]),
		]);
		let on = ObjectState::LightSwitch {
			on: true,
		};
		let shown = |name: &str| tiles.id(name).expect("a tile");
		let overlay = |name: &str, state, powered| {
			lit_lamp_overlay(&tiles, ObjectKind::LightSwitch, shown(name), state, powered)
		};
		assert_eq!(
			overlay("lighting_outdoor_01_41", on, true).as_deref(),
			Some("lighting_outdoor_01_on_41")
		);
		assert_eq!(overlay("lighting_outdoor_01_41", on, false), None, "no grid power");
		assert_eq!(
			overlay(
				"lighting_outdoor_01_41",
				ObjectState::LightSwitch {
					on: false
				},
				true
			),
			None
		);
		assert_eq!(
			overlay("lighting_outdoor_01_5", on, true),
			None,
			"a street light is lit at night only"
		);
	}

	#[test]
	fn a_room_switch_shows_its_picture_while_it_is_off_and_power_reaches_it() {
		let tiles = flat_catalog(&[
			("lighting_indoor_01_1", &[], &[]),
			("lighting_indoor_01_on_1", &[], &[]),
		]);
		let state = |on| ObjectState::LightSwitch {
			on,
		};
		let shown = tiles.id("lighting_indoor_01_1").expect("a tile");
		let overlay = |on, powered| {
			lit_lamp_overlay(&tiles, ObjectKind::LightSwitch, shown, state(on), powered)
		};
		assert_eq!(overlay(false, true).as_deref(), Some("lighting_indoor_01_on_1"));
		assert_eq!(overlay(true, true), None, "a lit room's switch shows no picture");
		assert_eq!(overlay(false, false), None, "no power reaches it");
	}
}
