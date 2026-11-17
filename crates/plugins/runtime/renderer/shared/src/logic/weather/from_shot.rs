//! The weather of a scene's shot: the climate channels the scene sets by their constant names (the harness's stand-in for a climate that
//! runs), turned into the frame's weather.

use std::sync::Arc;

use super::channels::{CLEAR_FOG_COLOUR, WeatherChannels, WeatherView};
use super::frame::{LayerRun, WeatherFrame, WorldFacts};
use super::options::WeatherOptions;
use super::textures::WeatherTextures;
use crate::scene::Shot;

const PRECIPITATION: &str = "FLOAT_PRECIPITATION_INTENSITY";
const WIND: &str = "FLOAT_WIND_INTENSITY";
const WIND_ANGLE: &str = "FLOAT_WIND_ANGLE_INTENSITY";
const FOG: &str = "FLOAT_FOG_INTENSITY";
const CLOUD: &str = "FLOAT_CLOUD_INTENSITY";
const IS_SNOW: &str = "BOOL_IS_SNOW";
/// The seed of the layer of a picture made from a scene: the same picture every time.
const SCENE_SEED: u64 = 0x5EED;

/// The channel values a shot sets; the gust follows the wind (a scene holds no gust of its own).
pub fn channels_of_shot(shot: &Shot) -> WeatherChannels {
	let value = |name: &str| shot.climate.get(name).copied().unwrap_or(0.0) as f32;
	let wind = value(WIND);
	WeatherChannels {
		precipitation: value(PRECIPITATION),
		is_snow: shot.climate_flags.get(IS_SNOW).copied().unwrap_or(false),
		cloud: value(CLOUD),
		fog: value(FOG),
		wind,
		wind_angle: value(WIND_ANGLE),
		// pzr:dev D785 a scene sets no gust, so the gust the streaks follow equals the wind intensity
		gust: wind,
		fog_colour: CLEAR_FOG_COLOUR,
	}
}

/// The fog the picture draws for the shot's channels: the climate's fog under the sandbox's cap.
pub fn drawn_fog_of(
	channels: &WeatherChannels,
	options: &WeatherOptions,
) -> f32 {
	channels.fog.min(options.fog_cap())
}

/// The weather frame of a shot, or `None` when its channels are all clear.
pub fn weather_frame_of_shot(
	shot: &Shot,
	picture: (u32, u32),
	camera_offset: (f32, f32),
	textures: Arc<WeatherTextures>,
	world: WorldFacts,
	indoors: bool,
) -> Option<WeatherFrame> {
	let channels = channels_of_shot(shot);
	if channels.is_clear() {
		return None;
	}
	Some(WeatherFrame {
		channels,
		options: WeatherOptions::DEFAULT,
		view: WeatherView {
			camera_offset,
			indoors,
			..WeatherView::new(picture, shot.settings.zoom as f32)
		},
		run: LayerRun::Steady {
			seed: SCENE_SEED,
		},
		textures,
		world,
	})
}

/// The weather frame of a played game's canvas: the world's facts and the picture's size, with clear channels; the window gives it the climate of
/// each frame when it lays the layers over a part of the canvas (`WeatherFrame::over_part`).
pub fn facts_frame(
	shot: &Shot,
	picture: (u32, u32),
	camera_offset: (f32, f32),
	textures: Arc<WeatherTextures>,
	world: WorldFacts,
	indoors: bool,
) -> WeatherFrame {
	WeatherFrame {
		channels: WeatherChannels::CLEAR,
		options: shot.live_weather.unwrap_or(WeatherOptions::DEFAULT),
		view: WeatherView {
			camera_offset,
			indoors,
			..WeatherView::new(picture, shot.settings.zoom as f32)
		},
		run: LayerRun::Live,
		textures,
		world,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::scene::SceneFile;

	fn shot_of(text: &str) -> Shot {
		SceneFile::parse(text, "t").unwrap().shots().remove(0)
	}

	#[test]
	fn a_clear_shot_has_no_weather() {
		assert!(channels_of_shot(&shot_of(r#"{"x": 1}"#)).is_clear());
	}

	#[test]
	fn a_phase_sets_rain_and_snow_by_the_climate_names() {
		let shot = shot_of(
			r#"{"x": 1, "phases": [{"name": "a", "climate": {"FLOAT_PRECIPITATION_INTENSITY": 0.5, "FLOAT_WIND_INTENSITY": 0.6},
			"bool": {"BOOL_IS_SNOW": true}}]}"#,
		);
		let channels = channels_of_shot(&shot);
		assert_eq!((channels.precipitation, channels.wind, channels.gust), (0.5, 0.6, 0.6));
		assert!(channels.is_snow);
	}
}
