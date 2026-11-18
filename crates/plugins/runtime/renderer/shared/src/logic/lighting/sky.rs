//! The sky light of a picture: the climate numbers the local player holds, made into the colour of an open square (`spec/render/lighting-sky.md`).
//!
//! A picture that is not of a played game has the numbers of a clear day at the hour the rules fix (a run for tests, LS12) or at noon, with the
//! climate overrides a scene sets on top (`climate`, `climate_colours`): a stand-in with the numbers' measured shape, deviation D129. A played
//! game's picture takes the climate manager's numbers through those overrides (`LiveClimate`).

use pz_light::{ClimateLight, ExteriorColour, Light, SkySettings, ambient_light, sky_light};

use crate::rules::RenderRules;
use crate::scene::Shot;

/// The hour of a picture whose hour no setting fixes: a clear noon (every parity scene was lit by the day's full light).
const DEFAULT_HOUR: f32 = 12.0;
/// The scene's names of the climate floats the sky light reads (`ClimateManager` float ids, docs/dev/tool-formats.md section 1.1).
const AMBIENT: &str = "FLOAT_AMBIENT";
const NIGHT_STRENGTH: &str = "FLOAT_NIGHT_STRENGTH";
pub(super) const DAYLIGHT_STRENGTH: &str = "FLOAT_DAYLIGHT_STRENGTH";
pub(super) const DESATURATION: &str = "FLOAT_DESATURATION";
/// The moon float of the date: our own name, a played game sets it (a scene file has the start date's).
pub(super) const MOON: &str = "FLOAT_MOON";

/// The climate numbers of a shot: a clear day at the hour of the rules, then the shot's overrides.
pub fn climate_of(
	shot: &Shot,
	rules: &RenderRules,
) -> ClimateLight {
	let hour = rules
		.fixed_hour_hundredths
		.map_or(DEFAULT_HOUR, |hundredths| f32::from(hundredths) / 100.0);
	let mut climate = ClimateLight::at_hour(hour);
	let overridden = |name: &str, value: &mut f32| {
		if let Some(set) = shot.climate.get(name) {
			*value = *set as f32;
		}
	};
	overridden(AMBIENT, &mut climate.ambient);
	overridden(NIGHT_STRENGTH, &mut climate.night_strength);
	overridden(DAYLIGHT_STRENGTH, &mut climate.daylight_strength);
	overridden(DESATURATION, &mut climate.desaturation);
	overridden(MOON, &mut climate.moon);
	if let Some(light) = shot.global_light {
		climate.exterior = ExteriorColour {
			red: light.exterior[0] as f32,
			green: light.exterior[1] as f32,
			blue: light.exterior[2] as f32,
			alpha: light.exterior_alpha as f32,
		};
	}
	climate
}

/// What the sky gives a picture: the light of an open square and the grey of the sprites that force the ambient (LD6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkyColours {
	pub ground: Light,
	pub ambient: Light,
	/// The night is strong enough for street lights to shine (LS-S7).
	pub street_lights_are_on: bool,
}

/// LS-S7: the night strength from which street lights shine.
const STREET_LIGHT_NIGHT_STRENGTH: f32 = 0.5;

/// The sky colours of a shot for the local player.
pub fn sky_colours_of(
	shot: &Shot,
	rules: &RenderRules,
) -> SkyColours {
	let climate = climate_of(shot, rules);
	let settings = sky_settings(rules);
	SkyColours {
		ground: sky_light(&climate, &settings),
		ambient: ambient_light(&climate, &settings),
		street_lights_are_on: climate.night_strength >= STREET_LIGHT_NIGHT_STRENGTH,
	}
}

fn sky_settings(rules: &RenderRules) -> SkySettings {
	SkySettings {
		swaps_red_and_blue: rules.sky_light_swaps_red_and_blue,
		..SkySettings::default()
	}
}

/// The sky light of a shot for the local player. The player's traits and the sandbox's night darkness are not read yet: the default start has
/// none of the first and the normal setting of the second.
pub fn sky_light_of(
	shot: &Shot,
	rules: &RenderRules,
) -> Light {
	sky_light(&climate_of(shot, rules), &sky_settings(rules))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::scene::SceneFile;

	fn shot(text: &str) -> Shot {
		SceneFile::parse(text, "t").unwrap().shots().remove(0)
	}

	fn sky(
		text: &str,
		rules: &RenderRules,
	) -> Light {
		sky_light_of(&shot(text), rules)
	}

	#[test]
	fn li10_a_plain_scene_is_lit_as_a_clear_noon() {
		assert_eq!(sky(r#"{"x": 1}"#, &RenderRules::FAITHFUL), Light::FULL);
	}

	#[test]
	fn the_hour_the_rules_fix_gives_the_dark_of_night() {
		let night = RenderRules {
			fixed_hour_hundredths: Some(100),
			..RenderRules::FAITHFUL
		};
		assert_eq!(sky(r#"{"x": 1}"#, &night), Light::grey(47));
	}

	#[test]
	fn li10_the_ambient_a_scene_sets_gives_the_ground_law() {
		// lighting.md Li10 with a white colour: ambient 0.2 reads 163, 0.25 reads 184.
		let white =
			r#""climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": [1, 1, 1], "int": [1, 1, 1]}}"#;
		let scene = |ambient: f64| {
			format!(
				r#"{{"climate": {{"FLOAT_AMBIENT": {ambient}, "FLOAT_NIGHT_STRENGTH": 0.0, "FLOAT_DAYLIGHT_STRENGTH": 0.5, "FLOAT_DESATURATION": 0.0}}, {white}}}"#
			)
		};
		assert_eq!(sky(&scene(0.2), &RenderRules::FAITHFUL), Light::grey(163));
		assert_eq!(sky(&scene(0.25), &RenderRules::FAITHFUL), Light::grey(184));
	}

	#[test]
	fn ls6_the_red_of_the_sky_colour_lights_the_ground_blue_unless_the_quirk_is_off() {
		let text = r#"{"climate": {"FLOAT_AMBIENT": 0.2, "FLOAT_DESATURATION": 0.0}, "climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": [1, 0, 0], "int": [1, 1, 1]}}}"#;
		assert_eq!(sky(text, &RenderRules::FAITHFUL), Light::new(0, 0, 163));
		let clean = RenderRules {
			sky_light_swaps_red_and_blue: false,
			..RenderRules::FAITHFUL
		};
		assert_eq!(sky(text, &clean), Light::new(163, 0, 0));
	}

	#[test]
	fn a_phase_overrides_the_scene() {
		let text = r#"{"climate": {"FLOAT_AMBIENT": 0.0}, "climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": [1, 1, 1], "int": [1, 1, 1]}},
			"phases": [{"name": "a", "climate": {"FLOAT_AMBIENT": 0.2}}]}"#;
		assert_eq!(sky(text, &RenderRules::FAITHFUL).red, 163);
	}
}
