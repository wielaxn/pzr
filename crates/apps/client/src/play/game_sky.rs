//! The sky of a played game: what its climate manager and its clock tell the pictures (spec lighting-sky, "Inputs"; weather-draw.md WD10).

use pz_climate::types::float_channel_id::FloatChannelId;
use pz_climate::{ClimateManager, WorldClock};
use pz_entities::Runner;
use pz_render_shared::lighting::LiveClimate;
use pz_render_shared::weather::WeatherOptions;

use crate::play::game_weather::WeatherSandbox;

/// The light channels, global light colour, desaturation, moon and ground snow of the game's climate manager, once it has updated: its channels read
/// zero before that, and the picture is then lit as a clear noon. A change draws the canvas again, so what changes by the tick (rain, fog, wind) is
/// not in it (`live_weather_of`).
pub fn live_climate_of(
	runner: &Runner,
	sandbox: &WeatherSandbox,
	weather_options: WeatherOptions,
) -> Option<LiveClimate> {
	let manager = runner.resources.read::<ClimateManager>()?;
	if !manager.is_updated() {
		return None;
	}
	let clock = runner.resources.read::<WorldClock>()?;
	let date = clock.date();
	let light = manager.global_light().final_value().exterior;
	Some(LiveClimate {
		light_channels: manager.light_inputs(),
		desaturation: manager.value(FloatChannelId::Desaturation),
		global_light: [light.red, light.green, light.blue, light.alpha],
		moon: manager.moon_float(date),
		snow_target: manager.ground_snow_shown(date).filter(|_| sandbox.snow_on_ground),
		weather_options,
	})
}
