//! The intensity pipeline (spec weather-draw.md WD1, ledger `render.weather.pipeline.001`): the layer follows the climate's final values by a
//! fixed step per update, times the update's multiplier, so a rain of 1.0 reaches full strength 200 updates after it starts.

use super::channels::WeatherChannels;
use super::options::WeatherOptions;

/// The step of the intensities, the wind and the shares per update.
pub const INTENSITY_STEP: f32 = 0.005;
/// The step of the gust the streaks follow.
pub const GUST_STEP: f32 = 0.025;
/// The step of the indoors factor.
pub const INDOORS_STEP: f32 = 0.05;
/// The wind angle factor of the streak slant that rain and snow move toward.
pub const RAIN_SLANT_FACTOR: f32 = 0.6;
pub const SNOW_SLANT_FACTOR: f32 = 0.3;
/// A drawn precipitation above 0 is `LOWEST + SPAN x intensity`.
const LOWEST_DRAWN_PRECIPITATION: f32 = 0.05;
const DRAWN_PRECIPITATION_SPAN: f32 = 0.95;

/// Moves `value` toward `target` by at most `step`.
pub fn step_toward(
	value: f32,
	target: f32,
	step: f32,
) -> f32 {
	if value < target {
		(value + step).min(target)
	} else {
		(value - step).max(target)
	}
}

/// The precipitation a picture draws for the climate's intensity: capped by the sandbox, then, above 0, mapped to `0.05 + 0.95 p`.
pub fn drawn_precipitation(
	intensity: f32,
	options: &WeatherOptions,
) -> f32 {
	let capped = intensity.clamp(0.0, 1.0) * options.rain_cap();
	if capped > 0.0 {
		LOWEST_DRAWN_PRECIPITATION + DRAWN_PRECIPITATION_SPAN * capped
	} else {
		0.0
	}
}

/// The values the layer has reached so far.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SteppedValues {
	pub cloud: f32,
	pub fog: f32,
	pub wind: f32,
	pub wind_angle: f32,
	/// The squared gust the streaks slant by.
	pub gust_squared: f32,
	pub rain_share: f32,
	pub snow_share: f32,
	pub rain_slant_factor: f32,
	pub snow_slant_factor: f32,
	/// 1 outdoors, 0 once the player has been indoors for 20 updates.
	pub outdoors: f32,
}

impl SteppedValues {
	/// The values after one update toward `channels`.
	pub fn after_update(
		&self,
		channels: &WeatherChannels,
		options: &WeatherOptions,
		indoors: bool,
		delta: f32,
	) -> SteppedValues {
		let step = INTENSITY_STEP * delta;
		let drawn = drawn_precipitation(channels.precipitation, options);
		let (rain_target, snow_target) = if channels.is_snow {
			(0.0, drawn)
		} else {
			(drawn, 0.0)
		};
		SteppedValues {
			cloud: step_toward(self.cloud, channels.cloud, step),
			fog: step_toward(self.fog, channels.fog.min(options.fog_cap()), step),
			wind: step_toward(self.wind, channels.wind, step),
			wind_angle: step_toward(self.wind_angle, channels.wind_angle, step),
			gust_squared: step_toward(
				self.gust_squared,
				channels.gust * channels.gust,
				GUST_STEP * delta,
			),
			rain_share: step_toward(self.rain_share, rain_target, step),
			snow_share: step_toward(self.snow_share, snow_target, step),
			rain_slant_factor: step_toward(self.rain_slant_factor, RAIN_SLANT_FACTOR, step),
			snow_slant_factor: step_toward(self.snow_slant_factor, SNOW_SLANT_FACTOR, step),
			outdoors: step_toward(
				self.outdoors,
				if indoors {
					0.0
				} else {
					1.0
				},
				INDOORS_STEP * delta,
			),
		}
	}

	/// The values the updates settle on for `channels`: a picture of a steady weather.
	pub fn settled(
		channels: &WeatherChannels,
		options: &WeatherOptions,
		indoors: bool,
	) -> SteppedValues {
		let drawn = drawn_precipitation(channels.precipitation, options);
		SteppedValues {
			cloud: channels.cloud,
			fog: channels.fog.min(options.fog_cap()),
			wind: channels.wind,
			wind_angle: channels.wind_angle,
			gust_squared: channels.gust * channels.gust,
			rain_share: if channels.is_snow {
				0.0
			} else {
				drawn
			},
			snow_share: if channels.is_snow {
				drawn
			} else {
				0.0
			},
			rain_slant_factor: RAIN_SLANT_FACTOR,
			snow_slant_factor: SNOW_SLANT_FACTOR,
			outdoors: if indoors {
				0.0
			} else {
				1.0
			},
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_rain_of_one_reaches_full_strength_after_two_hundred_updates() {
		let channels = WeatherChannels {
			precipitation: 1.0,
			..WeatherChannels::CLEAR
		};
		let options = WeatherOptions::DEFAULT;
		let mut values = SteppedValues::default();
		for _ in 0..199 {
			values = values.after_update(&channels, &options, false, 1.0);
		}
		assert!(values.rain_share < 1.0);
		values = values.after_update(&channels, &options, false, 1.0);
		assert!((values.rain_share - 1.0).abs() < 1e-4);
	}

	#[test]
	fn the_drawn_precipitation_is_capped_then_mapped() {
		let capped = WeatherOptions {
			max_rain_fx: 3,
			..WeatherOptions::DEFAULT
		};
		assert_eq!(drawn_precipitation(0.0, &capped), 0.0);
		assert!((drawn_precipitation(1.0, &WeatherOptions::DEFAULT) - 1.0).abs() < 1e-6);
		assert!((drawn_precipitation(1.0, &capped) - (0.05 + 0.95 * 0.5)).abs() < 1e-6);
	}

	#[test]
	fn snow_feeds_the_snow_share_and_not_the_rain_share() {
		let channels = WeatherChannels {
			precipitation: 0.5,
			is_snow: true,
			..WeatherChannels::CLEAR
		};
		let settled = SteppedValues::settled(&channels, &WeatherOptions::DEFAULT, false);
		assert_eq!(settled.rain_share, 0.0);
		assert!(settled.snow_share > 0.0);
	}
}
