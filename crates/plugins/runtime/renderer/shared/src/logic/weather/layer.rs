//! The weather layer: the stepped values, the particles of rain, snow and cloud, and the quads a picture draws from them (spec
//! weather-draw.md WD1 to WD7a, ledger `render.weather.pipeline.001`, `.precip.001`, `.cloud.001`).

use super::channels::{WeatherChannels, WeatherView};
use super::clouds::{CloudLayer, cloud_direction_degrees};
use super::draw::WeatherDraw;
use super::options::{PrecipitationDrawing, WeatherOptions};
use super::rain::{RAIN_STREAKS, RainTile, RainUpdate};
use super::random::WeatherRandom;
use super::slant::layer_angle_degrees;
use super::snow::{SNOW_FLAKES, SnowTile, SnowUpdate};
use super::steps::SteppedValues;

/// The streaks and flakes of a layer at its start stand where they are drawn after this many updates of the steady weather.
const SETTLING_UPDATES: u32 = 220;
/// The wind speed of the clouds is worked out again every this many updates.
const CLOUD_SPEED_PERIOD: u32 = 16;
const WIND_SPEED_PER_GUST: f32 = 6.0;
const CLOUD_WIND_BASE: f32 = 4.0;
const CLOUD_WIND_PER_ANGLE: f32 = 16.0;
const LEAST_WIND_SPEED: f32 = 1.0;

/// The share of the particles shown at a zoom (spec WD3): 1 at zoom 0.5, 0.8125 at zoom 1, 0.4375 at zoom 2.
pub fn shown_share_of_zoom(zoom: f32) -> f32 {
	1.0 - (zoom - 0.5) * 0.5 * 0.75
}

/// How far a zoom above 1 enlarges flakes and lengthens streaks: 0 at zoom 1 or below, 1 at zoom 2.5 and more (WD5).
pub fn zoom_enlargement(zoom: f32) -> f32 {
	((zoom - 1.0) * 2.0 / 3.0).clamp(0.0, 1.0)
}

/// The weather layer of one client.
#[derive(Debug, Clone)]
pub struct WeatherLayer {
	values: SteppedValues,
	rain: RainTile,
	snow: SnowTile,
	clouds: CloudLayer,
	random: WeatherRandom,
	updates: u32,
	cloud_wind_speed: f32,
	/// How far the fog's noise has drifted with the wind (spec WD7).
	fog_drift: (f32, f32),
}

impl WeatherLayer {
	/// A layer that has seen no weather yet.
	pub fn new(seed: u64) -> WeatherLayer {
		let mut random = WeatherRandom::seeded(seed);
		WeatherLayer {
			values: SteppedValues::default(),
			rain: RainTile::new(&mut random),
			snow: SnowTile::new(&mut random),
			clouds: CloudLayer::new(&mut random),
			random,
			updates: 0,
			cloud_wind_speed: LEAST_WIND_SPEED,
			fog_drift: (0.0, 0.0),
		}
	}

	/// A layer of a steady weather, as it looks long after the weather began: for a picture made without the updates that led to it.
	pub fn settled(
		seed: u64,
		channels: &WeatherChannels,
		view: &WeatherView,
		options: &WeatherOptions,
	) -> WeatherLayer {
		let mut layer = WeatherLayer::new(seed);
		layer.values = SteppedValues::settled(channels, options, view.indoors);
		for _ in 0..SETTLING_UPDATES {
			layer.update(1.0, channels, view, options);
		}
		layer
	}

	/// One update of the layer, `delta` the update's multiplier.
	pub fn update(
		&mut self,
		delta: f32,
		channels: &WeatherChannels,
		view: &WeatherView,
		options: &WeatherOptions,
	) {
		self.values = self.values.after_update(channels, options, view.indoors, delta);
		let wind_speed = self.streak_wind_speed();
		let shown = shown_share_of_zoom(view.zoom);
		let count = |share: f32, tile_size: usize| {
			((tile_size as f32 * share * shown).floor() as usize).min(tile_size)
		};
		let speed_multiplier = options.precipitation_speed;
		self.rain.update(
			&RainUpdate {
				delta,
				layer_angle: layer_angle_degrees(
					self.values.wind_angle,
					self.values.gust_squared,
					self.values.rain_slant_factor,
				),
				gust_squared: self.values.gust_squared,
				wind_speed,
				speed_multiplier,
				shown_count: count(self.values.rain_share, RAIN_STREAKS),
			},
			&mut self.random,
		);
		self.snow.update(
			&SnowUpdate {
				delta,
				layer_angle: layer_angle_degrees(
					self.values.wind_angle,
					self.values.gust_squared,
					self.values.snow_slant_factor,
				),
				gust_squared: self.values.gust_squared,
				wind_speed,
				speed_multiplier,
				shown_count: count(self.values.snow_share, SNOW_FLAKES),
			},
			&mut self.random,
		);
		if self.updates.is_multiple_of(CLOUD_SPEED_PERIOD) {
			self.cloud_wind_speed = self.cloud_wind_speed_now();
		}
		self.clouds.update(
			delta,
			cloud_direction_degrees(self.values.wind_angle),
			self.cloud_wind_speed,
		);
		self.drift_fog(delta);
		self.updates = self.updates.wrapping_add(1);
	}

	/// The fog's noise moves by the wind along `pi - (wind angle - 3 pi / 4)` (spec WD7); with no wind, or no fog, it stands still.
	fn drift_fog(
		&mut self,
		delta: f32,
	) {
		if self.values.fog <= 0.0 {
			return;
		}
		// pzr:dev D783 the fog's drift direction uses the clouds' wind direction for the wind angle in radians (the mapping of the climate's angle is not in the spec)
		let wind_angle = cloud_direction_degrees(self.values.wind_angle).to_radians();
		let heading = std::f32::consts::PI - (wind_angle - 0.75 * std::f32::consts::PI);
		self.fog_drift.0 += heading.cos() * self.values.wind * delta;
		self.fog_drift.1 += heading.sin() * self.values.wind * delta;
	}

	/// The fog's noise drift so far.
	pub fn fog_drift(&self) -> (f32, f32) {
		self.fog_drift
	}

	fn streak_wind_speed(&self) -> f32 {
		(WIND_SPEED_PER_GUST * self.values.gust_squared).max(LEAST_WIND_SPEED)
	}

	fn cloud_wind_speed_now(&self) -> f32 {
		let angle = self.values.wind_angle.abs();
		(WIND_SPEED_PER_GUST * self.values.wind * (CLOUD_WIND_BASE + CLOUD_WIND_PER_ANGLE * angle))
			.max(LEAST_WIND_SPEED)
	}

	/// The values the layer has reached.
	pub fn values(&self) -> &SteppedValues {
		&self.values
	}

	/// The quads of the picture: clouds, then snow, then rain.
	pub fn draw(
		&self,
		view: &WeatherView,
		options: &WeatherOptions,
	) -> WeatherDraw {
		let mut quads = Vec::new();
		self.clouds.quads(view, self.values.cloud, self.values.outdoors, &mut quads);
		if options.precipitation != PrecipitationDrawing::Off {
			let enlargement = zoom_enlargement(view.zoom);
			self.snow.quads(view, self.values.wind, 1.0 + enlargement, &mut quads);
			self.rain.quads(
				view,
				layer_angle_degrees(
					self.values.wind_angle,
					self.values.gust_squared,
					self.values.rain_slant_factor,
				),
				self.values.gust_squared,
				1.0 + 2.0 * enlargement,
				self.values.outdoors,
				1.0 - 0.2 * self.values.wind,
				&mut quads,
			);
		}
		WeatherDraw {
			quads,
			fog_intensity: self.values.fog,
			fog_drift: self.fog_drift,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::weather::WeatherSprite;

	fn rain(precipitation: f32) -> WeatherChannels {
		WeatherChannels {
			precipitation,
			..WeatherChannels::CLEAR
		}
	}

	fn streaks_of(
		channels: &WeatherChannels,
		zoom: f32,
	) -> usize {
		let view = WeatherView::new((1280, 720), zoom);
		let layer = WeatherLayer::settled(3, channels, &view, &WeatherOptions::DEFAULT);
		layer
			.draw(&view, &WeatherOptions::DEFAULT)
			.quads
			.iter()
			.filter(|q| q.sprite == WeatherSprite::White)
			.count()
	}

	#[test]
	fn clear_weather_draws_nothing() {
		let view = WeatherView::new((1280, 720), 1.0);
		let layer =
			WeatherLayer::settled(3, &WeatherChannels::CLEAR, &view, &WeatherOptions::DEFAULT);
		assert!(layer.draw(&view, &WeatherOptions::DEFAULT).is_empty());
	}

	#[test]
	fn a_rain_of_one_shows_832_streaks_per_tile_at_zoom_one() {
		// 1,280 x 720 holds 3.5 tiles of 512 x 512: about 2,900 streaks (spec WD3)
		let count = streaks_of(&rain(1.0), 1.0);
		assert!((2600..3300).contains(&count), "{count}");
	}

	#[test]
	fn the_streaks_are_linear_in_the_mapped_intensity() {
		let (quarter, full) = (streaks_of(&rain(0.25), 1.0), streaks_of(&rain(1.0), 1.0));
		let ratio = quarter as f32 / full as f32;
		assert!((ratio - 0.2875 / 1.0).abs() < 0.06, "{ratio}");
	}

	#[test]
	fn the_zoom_shows_fewer_streaks() {
		assert!(streaks_of(&rain(1.0), 2.0) < streaks_of(&rain(1.0), 1.0) / 2 + 500);
	}

	#[test]
	fn a_slanted_wind_turns_every_streak() {
		let mut channels = rain(1.0);
		channels.wind = 0.6;
		channels.gust = 0.6;
		channels.wind_angle = 1.0;
		let view = WeatherView::new((1280, 720), 1.0);
		let layer = WeatherLayer::settled(3, &channels, &view, &WeatherOptions::DEFAULT);
		let draw = layer.draw(&view, &WeatherOptions::DEFAULT);
		let rights = draw
			.quads
			.iter()
			.filter(|q| q.sprite == WeatherSprite::White && q.axis[0] > 0.2)
			.count();
		assert!(rights > 2000, "{rights}");
	}

	#[test]
	fn the_precipitation_option_three_draws_no_rain() {
		let view = WeatherView::new((1280, 720), 1.0);
		let off = WeatherOptions {
			precipitation: PrecipitationDrawing::Off,
			..WeatherOptions::DEFAULT
		};
		let layer = WeatherLayer::settled(3, &rain(1.0), &view, &off);
		assert!(layer.draw(&view, &off).is_empty());
	}
}
