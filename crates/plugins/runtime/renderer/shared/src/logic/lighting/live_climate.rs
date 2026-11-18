//! The climate of a game being played, as the picture reads it: the climate manager's light channels, global light colour and desaturation, the moon,
//! the snow on the ground and the options that change how the weather is drawn (`spec/render/lighting-sky.md`, "Inputs"; weather-draw.md WD10).
//! A client's pictures take it in place of the clear noon a picture is otherwise lit with.

use super::sky::{DAYLIGHT_STRENGTH, DESATURATION, MOON};
use crate::scene::{GlobalLightOverride, Shot};
use crate::weather::WeatherOptions;

/// What a game tells the picture about its sky and its ground. It is compared between passes: a change draws the canvas again, so only what changes
/// by the game minute is in it; the weather's channels that change by the tick (rain, fog, wind) go to the window's layers beside it (`LiveWeather`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveClimate {
	/// The climate manager's ambient, night strength and daylight strength, by the scene's names of the float channels (`ClimateManager::light_inputs`).
	pub light_channels: [(&'static str, f32); 3],
	/// The climate manager's desaturation channel, 0 to 1.
	pub desaturation: f32,
	/// The climate manager's global light colour outdoors: red, green, blue and alpha.
	pub global_light: [f32; 4],
	/// The moon float of the game's date (0 new, 1 full).
	pub moon: f32,
	/// The snow target (1 to 100) the ground shows, when it shows snow (`ClimateManager::ground_snow_shown`).
	pub snow_target: Option<i32>,
	/// The options that change how the weather is drawn; the canvas's weather facts (the fog rows, the mask) are made under them.
	pub weather_options: WeatherOptions,
}

impl LiveClimate {
	/// The season tint of the whole picture (`lighting.md` Li13): the climate's desaturation times its daylight strength, the share of the way the finished
	/// picture is moved toward its own luminance.
	pub fn season_tint(&self) -> f32 {
		let daylight = self
			.light_channels
			.iter()
			.find(|(name, _)| *name == DAYLIGHT_STRENGTH)
			.map_or(1.0, |(_, value)| *value);
		(self.desaturation * daylight).clamp(0.0, 1.0)
	}

	/// Puts this climate in `shot` as the overrides a scene file would set: the manager's channels and colour are the sky's own, the ground shows the
	/// manager's snow, and the shot's frame carries the world's weather facts.
	pub fn apply_to(
		&self,
		shot: &mut Shot,
	) {
		for (name, value) in self.light_channels {
			shot.climate.insert(name.to_owned(), f64::from(value));
		}
		shot.climate.insert(DESATURATION.to_owned(), f64::from(self.desaturation));
		shot.climate.insert(MOON.to_owned(), f64::from(self.moon));
		let [red, green, blue, alpha] = self.global_light.map(f64::from);
		shot.global_light = Some(GlobalLightOverride {
			exterior: [red, green, blue],
			exterior_alpha: alpha,
		});
		shot.snow_target = self.snow_target;
		shot.live_weather = Some(self.weather_options);
	}
}

#[cfg(test)]
mod tests {
	use pz_light::{ClimateLight, Light};

	use super::*;
	use crate::lighting::sky::sky_light_of;
	use crate::rules::RenderRules;
	use crate::scene::SceneFile;

	const CHANNELS: [&str; 3] =
		["FLOAT_AMBIENT", "FLOAT_NIGHT_STRENGTH", "FLOAT_DAYLIGHT_STRENGTH"];

	fn shot() -> Shot {
		SceneFile::parse(r#"{"x": 1}"#, "t").unwrap().shots().remove(0)
	}

	/// A climate whose colour, desaturation and moon are the measured clear day's at `hour` and whose channels are the given ones.
	fn climate(
		ambient: f32,
		night: f32,
		hour: f32,
	) -> LiveClimate {
		let day = ClimateLight::at_hour(hour);
		LiveClimate {
			light_channels: [(CHANNELS[0], ambient), (CHANNELS[1], night), (CHANNELS[2], ambient)],
			desaturation: day.desaturation,
			global_light: [day.exterior.red, day.exterior.green, day.exterior.blue, day.exterior.alpha],
			moon: day.moon,
			snow_target: None,
			weather_options: WeatherOptions::DEFAULT,
		}
	}

	fn sky(
		ambient: f32,
		night: f32,
		hour: f32,
	) -> Light {
		let mut shot = shot();
		climate(ambient, night, hour).apply_to(&mut shot);
		sky_light_of(&shot, &RenderRules::FAITHFUL)
	}

	#[test]
	fn li13_the_season_tint_is_the_desaturation_times_the_daylight_strength() {
		let mut held = climate(0.8, 0.0, 12.0);
		held.desaturation = 0.5;
		held.light_channels[2] = (CHANNELS[2], 0.8);
		assert!((held.season_tint() - 0.4).abs() < 1e-6);
		held.light_channels[2] = (CHANNELS[2], 0.0);
		assert_eq!(held.season_tint(), 0.0, "it vanishes at night");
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
	fn the_manager_decides_the_ambient() {
		assert!(sky(0.1, 0.8, 5.0).red < sky(0.2, 0.8, 5.0).red);
	}

	#[test]
	fn the_managers_colour_and_moon_light_the_picture_not_a_table_of_the_hour() {
		let mut dim_moon = climate(0.0, 1.0, 3.0);
		dim_moon.moon = 0.0;
		let (mut with, mut without) = (shot(), shot());
		climate(0.0, 1.0, 3.0).apply_to(&mut with);
		dim_moon.apply_to(&mut without);
		let rules = RenderRules::FAITHFUL;
		assert!(sky_light_of(&without, &rules).red < sky_light_of(&with, &rules).red);
		let mut red = climate(0.855, 0.0, 12.0);
		red.global_light = [1.0, 0.0, 0.0, 1.0];
		let mut shot = shot();
		red.apply_to(&mut shot);
		assert_ne!(sky_light_of(&shot, &rules), Light::FULL);
	}

	#[test]
	fn the_snow_and_the_weather_options_reach_the_shot() {
		let mut snowy = climate(0.855, 0.0, 12.0);
		snowy.snow_target = Some(60);
		let mut shot = shot();
		snowy.apply_to(&mut shot);
		assert_eq!(shot.snow_target, Some(60));
		assert_eq!(shot.live_weather, Some(WeatherOptions::DEFAULT));
	}
}
