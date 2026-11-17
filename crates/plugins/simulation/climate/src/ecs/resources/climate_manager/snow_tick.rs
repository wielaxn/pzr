//! The snow and the wet ground at each tick and update (spec weather WP19 and WP20).

use super::ClimateManager;
use crate::logic::day_season::day_season;
use crate::snow::snow_ground::SnowTick;
use crate::types::clock_reading::ClockReading;
use crate::types::float_channel_id::FloatChannelId;

/// The `ClimateCycle` values with endless snow and endless blizzard: the ground stays under snow.
const ENDLESS_SNOW_CYCLES: [u8; 2] = [5, 6];
const WINTER_ID: u8 = 5;

impl ClimateManager {
	/// Counts the tick for the hour's snow, or closes the hour at its first tick.
	pub(super) fn run_snow(
		&mut self,
		reading: &ClockReading,
	) {
		let forced = self.force_snow || ENDLESS_SNOW_CYCLES.contains(&self.settings.climate_cycle);
		if forced != self.snow_ground.is_forced() {
			self.snow_ground.set_forced(forced);
		}
		let hour = reading.age_hours.floor() as i64;
		if self.last_snow_hour != Some(hour) {
			self.last_snow_hour = Some(hour);
			let winter = day_season(reading.date, self.settings.temperature).id == WINTER_ID;
			self.snow_ground.close_hour(winter);
			return;
		}
		self.snow_ground.accumulate(&SnowTick {
			precipitation: self.value(FloatChannelId::PrecipitationIntensity),
			is_snow: self.snow.final_value(),
			temperature: self.value(FloatChannelId::Temperature),
			daylight: self.value(FloatChannelId::DaylightStrength),
		});
	}

	/// The snow target a picture of the ground shows on `date` (weather WP19, draw WD10): the cell's target while the season is winter or snow
	/// is forced; none when the target is 0 or the season is another (a thaw leaves the target for days, the ground is bare).
	pub fn ground_snow_shown(
		&self,
		date: pz_core::CalendarDate,
	) -> Option<i32> {
		let winter = day_season(date, self.settings.temperature).id == WINTER_ID;
		let target = self.snow_ground.target();
		(target > 0 && (winter || self.snow_ground.is_forced())).then_some(target)
	}

	/// `Core:setForceSnow`: the endless-snow ground.
	pub fn set_force_snow(
		&mut self,
		force: bool,
	) {
		self.force_snow = force;
	}

	pub fn is_force_snow(&self) -> bool {
		self.force_snow
	}

	/// One update of the game world for the puddles, with the update's thirty-frame multiplier.
	pub fn update_puddles(
		&mut self,
		multiplier: f32,
	) {
		let rain = if self.is_raining() {
			self.value(FloatChannelId::PrecipitationIntensity)
		} else {
			0.0
		};
		let temperature = self.value(FloatChannelId::Temperature);
		self.puddles.update(rain, temperature, multiplier);
	}
}
