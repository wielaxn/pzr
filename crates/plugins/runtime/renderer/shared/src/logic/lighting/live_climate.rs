//! The climate of a game being played, as the picture reads it: the climate manager's three light channels and the game's hour of the day
//! (`spec/render/lighting-sky.md`, "Inputs"). A client's pictures take it in place of the clear noon a picture is otherwise lit with.

use pz_light::ClimateLight;

use super::sky::DESATURATION;
use crate::scene::{GlobalLightOverride, Shot};

/// What a game tells the picture about its sky.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveClimate {
	/// The climate manager's ambient, night strength and daylight strength, by the scene's names of the float channels (`ClimateManager::light_inputs`).
	pub light_channels: [(&'static str, f32); 3],
	/// The game's hour of the day, 0 up to 24, which picks the colour of the light (the manager has no colour channel yet, D320).
	pub hour_of_day: f32,
}

impl LiveClimate {
	/// Puts this climate in `shot` as the overrides a scene file would set: the three channels the manager holds are its own; the desaturation and the
	/// colour of the light, and with it the moon, stay the measured shape of a clear day at the game's hour.
	// pzr:dev D320 the colour, its alpha and the desaturation of the sky light follow the hour of the day on the measured table of the start date; the climate manager has no colour channel
	pub fn apply_to(
		&self,
		shot: &mut Shot,
	) {
		for (name, value) in self.light_channels {
			shot.climate.insert(name.to_owned(), f64::from(value));
		}
		let clear_day = ClimateLight::at_hour(self.hour_of_day);
		shot.climate.insert(DESATURATION.to_owned(), f64::from(clear_day.desaturation));
		let colour = clear_day.exterior;
		shot.global_light = Some(GlobalLightOverride {
			exterior: [f64::from(colour.red), f64::from(colour.green), f64::from(colour.blue)],
			exterior_alpha: f64::from(colour.alpha),
		});
	}
}

#[cfg(test)]
mod tests {
	use pz_light::Light;

	use super::*;
	use crate::lighting::sky::sky_light_of;
	use crate::rules::RenderRules;
	use crate::scene::SceneFile;

	const CHANNELS: [&str; 3] =
		["FLOAT_AMBIENT", "FLOAT_NIGHT_STRENGTH", "FLOAT_DAYLIGHT_STRENGTH"];

	fn sky(
		ambient: f32,
		night: f32,
		hour_of_day: f32,
	) -> Light {
		let mut shot = SceneFile::parse(r#"{"x": 1}"#, "t").unwrap().shots().remove(0);
		LiveClimate {
			light_channels: [(CHANNELS[0], ambient), (CHANNELS[1], night), (CHANNELS[2], ambient)],
			hour_of_day,
		}
		.apply_to(&mut shot);
		sky_light_of(&shot, &RenderRules::FAITHFUL)
	}

	#[test]
	fn ls11_the_dark_of_night_is_the_games_47() {
		assert_eq!(sky(0.0, 1.0, 3.0), Light::grey(47));
	}

	#[test]
	fn ls11_a_day_hour_with_the_days_ambient_is_full() {
		assert_eq!(sky(0.855, 0.0, 12.0), Light::FULL);
	}

	#[test]
	fn the_manager_decides_the_ambient_the_hour_only_the_colour() {
		// the same hour with a lower ambient is darker: the ambient is the manager's
		assert!(sky(0.1, 0.8, 5.0).red < sky(0.2, 0.8, 5.0).red);
	}
}
