//! The weather of a game being played, as the picture reads it each frame: the climate's final channel values and the options that change how
//! they are drawn. The facts a canvas holds (the fog rows, the player's building) come with the canvas; these are what changes between canvases.

use super::channels::WeatherChannels;
use super::options::{PrecipitationDrawing, WeatherOptions};
use super::steps::drawn_precipitation;

/// What a game tells the picture of its weather.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveWeather {
	pub channels: WeatherChannels,
	pub options: WeatherOptions,
}

impl LiveWeather {
	/// Whether the picture draws anything of the weather now: rain or snow the options let through, cloud or fog under the sandbox's cap.
	pub fn is_drawn(&self) -> bool {
		let precipitation = self.options.precipitation != PrecipitationDrawing::Off
			&& drawn_precipitation(self.channels.precipitation, &self.options) > 0.0;
		precipitation
			|| self.channels.cloud > 0.0
			|| self.channels.fog.min(self.options.fog_cap()) > 0.0
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn weather(channels: WeatherChannels) -> LiveWeather {
		LiveWeather {
			channels,
			options: WeatherOptions::DEFAULT,
		}
	}

	#[test]
	fn clear_weather_draws_nothing() {
		assert!(!weather(WeatherChannels::CLEAR).is_drawn());
	}

	#[test]
	fn rain_is_drawn_unless_the_option_says_never() {
		let rain = WeatherChannels {
			precipitation: 0.5,
			..WeatherChannels::CLEAR
		};
		assert!(weather(rain).is_drawn());
		let never = LiveWeather {
			options: WeatherOptions {
				precipitation: PrecipitationDrawing::Off,
				..WeatherOptions::DEFAULT
			},
			channels: rain,
		};
		assert!(!never.is_drawn());
	}

	#[test]
	fn fog_the_sandbox_caps_to_nothing_is_not_drawn() {
		let fog = WeatherChannels {
			fog: 0.8,
			..WeatherChannels::CLEAR
		};
		assert!(weather(fog).is_drawn());
		let capped = LiveWeather {
			options: WeatherOptions {
				max_fog: 4,
				..WeatherOptions::DEFAULT
			},
			channels: fog,
		};
		assert!(!capped.is_drawn());
	}
}
