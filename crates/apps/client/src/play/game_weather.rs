//! The weather of a played game as the pictures draw it: the climate manager's channels of the frame and the options that change how they are drawn
//! (spec weather-draw.md "Inputs": the client options `renderPrecipitation`, `precipitationSpeedMultiplier` and `fogQuality`, the sandbox
//! `MaxRainFxIntensity`, `MaxFogIntensity` and `EnableSnowOnGround`).

use pz_climate::ClimateManager;
use pz_climate::types::float_channel_id::FloatChannelId;
use pz_entities::Runner;
use pz_options::{ClientOptionsStore, SandboxVariables};
use pz_render_shared::weather::{
	FogQuality, LiveWeather, PrecipitationDrawing, WeatherChannels, WeatherOptions,
};

const RENDER_PRECIPITATION: &str = "renderPrecipitation";
const PRECIPITATION_SPEED: &str = "precipitationSpeedMultiplier";
const FOG_QUALITY: &str = "fogQuality";
const MAX_RAIN_FX: &str = "MaxRainFxIntensity";
const MAX_FOG: &str = "MaxFogIntensity";
const SNOW_ON_GROUND: &str = "EnableSnowOnGround";
const DEFAULT_MAX_RAIN_FX: u8 = 1;
const DEFAULT_MAX_FOG: u8 = 1;

/// The sandbox values of the game that the weather's drawing reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherSandbox {
	pub max_rain_fx: u8,
	pub max_fog: u8,
	/// `EnableSnowOnGround`: false sets the snow target of the ground to 0.
	pub snow_on_ground: bool,
}

impl WeatherSandbox {
	pub fn of(sandbox: &SandboxVariables) -> WeatherSandbox {
		let number = |name: &str, default: u8| {
			sandbox.value(name).and_then(|text| text.trim().parse().ok()).unwrap_or(default)
		};
		WeatherSandbox {
			max_rain_fx: number(MAX_RAIN_FX, DEFAULT_MAX_RAIN_FX),
			max_fog: number(MAX_FOG, DEFAULT_MAX_FOG),
			snow_on_ground: sandbox
				.value(SNOW_ON_GROUND)
				.is_none_or(|text| !text.trim().eq_ignore_ascii_case("false")),
		}
	}
}

/// How the client's options and the game's sandbox have the weather drawn.
pub fn weather_options(
	options: &ClientOptionsStore,
	sandbox: &WeatherSandbox,
) -> WeatherOptions {
	let number = |name: &str| options.value(name).and_then(|text| text.trim().parse::<f32>().ok());
	let defaults = WeatherOptions::DEFAULT;
	WeatherOptions {
		precipitation: match number(RENDER_PRECIPITATION).map(|value| value as i32) {
			Some(2) => PrecipitationDrawing::Unmasked,
			Some(3) => PrecipitationDrawing::Off,
			_ => PrecipitationDrawing::Masked,
		},
		precipitation_speed: number(PRECIPITATION_SPEED).unwrap_or(defaults.precipitation_speed),
		max_rain_fx: sandbox.max_rain_fx,
		max_fog: sandbox.max_fog,
		fog_quality: match number(FOG_QUALITY).map(|value| value as i32) {
			Some(1) => FogQuality::Medium,
			Some(2) => FogQuality::Ellipse,
			_ => FogQuality::High,
		},
	}
}

/// The channels of the climate manager's final values, once the manager has updated.
pub fn weather_channels(manager: &ClimateManager) -> WeatherChannels {
	let wind = manager.value(FloatChannelId::WindIntensity);
	let fog_colour = manager.new_fog().final_value().exterior;
	WeatherChannels {
		precipitation: manager.value(FloatChannelId::PrecipitationIntensity),
		is_snow: manager.snow().final_value(),
		cloud: manager.value(FloatChannelId::CloudIntensity),
		fog: manager.value(FloatChannelId::FogIntensity),
		wind,
		wind_angle: manager.value(FloatChannelId::WindAngleIntensity),
		// pzr:dev D1000 the gust the streaks follow equals the wind intensity: the climate computes no gust yet (task W11c), so a streak never leans harder than the steady wind
		gust: wind,
		fog_colour: [fog_colour.red, fog_colour.green, fog_colour.blue],
	}
}

/// The weather of the game this frame, when its climate manager has updated.
pub fn live_weather_of(
	runner: &Runner,
	options: WeatherOptions,
) -> Option<LiveWeather> {
	let manager = runner.resources.read::<ClimateManager>()?;
	manager.is_updated().then(|| LiveWeather {
		channels: weather_channels(&manager),
		options,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	fn options_of(text: &str) -> ClientOptionsStore {
		ClientOptionsStore::from_file_text(None, Some(text)).expect("the options read")
	}

	fn sandbox_of(pairs: &[(&str, &str)]) -> SandboxVariables {
		let mut sandbox = SandboxVariables::defaults();
		for (name, value) in pairs {
			sandbox.set(name, value).expect("the variable is accepted");
		}
		sandbox
	}

	#[test]
	fn the_stock_defaults_draw_the_weather_masked_at_high_quality() {
		let options = weather_options(&options_of("VERSION=1\n"), &WeatherSandbox::of(&sandbox_of(&[])));
		assert_eq!(options, WeatherOptions::DEFAULT);
	}

	#[test]
	fn the_client_options_choose_the_drawing_of_rain_and_the_fog_quality() {
		let file = options_of("VERSION=1\nrenderPrecipitation=3\nprecipitationSpeedMultiplier=0.5\nfogQuality=2\n");
		let options = weather_options(&file, &WeatherSandbox::of(&sandbox_of(&[])));
		assert_eq!(options.precipitation, PrecipitationDrawing::Off);
		assert_eq!(options.precipitation_speed, 0.5);
		assert_eq!(options.fog_quality, FogQuality::Ellipse);
		let unmasked = options_of("VERSION=1\nrenderPrecipitation=2\nfogQuality=1\n");
		let options = weather_options(&unmasked, &WeatherSandbox::of(&sandbox_of(&[])));
		assert_eq!(options.precipitation, PrecipitationDrawing::Unmasked);
		assert_eq!(options.fog_quality, FogQuality::Medium);
	}

	#[test]
	fn the_sandbox_caps_the_drawn_rain_and_fog_and_can_switch_the_ground_snow_off() {
		let sandbox = WeatherSandbox::of(&sandbox_of(&[
			("MaxRainFxIntensity", "3"),
			("MaxFogIntensity", "4"),
			("EnableSnowOnGround", "false"),
		]));
		assert_eq!(sandbox, WeatherSandbox { max_rain_fx: 3, max_fog: 4, snow_on_ground: false });
		let options = weather_options(&options_of("VERSION=1\n"), &sandbox);
		assert_eq!((options.rain_cap(), options.fog_cap()), (0.5, 0.0));
	}
}
