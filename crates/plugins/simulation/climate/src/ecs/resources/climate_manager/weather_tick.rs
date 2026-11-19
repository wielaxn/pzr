//! What the manager does for the weather at each tick: the forecast, the front test of each new game hour, a running period's stages and what
//! the period writes on the channels (spec weather WP1 to WP3, WP7 to WP11, WP14).

use super::ClimateManager;
use crate::forecast::forecaster::ForecastBasis;
use crate::logic::day_calendar::ClockMoment;
use crate::logic::day_season::day_season;
use crate::logic::natural_climate::NaturalClimate;
use crate::types::clock_reading::ClockReading;
use crate::types::color_slot::ColorSlot;
use crate::types::float_channel::FloatChannel;
use crate::types::float_channel_id::FloatChannelId;
use crate::weather_period::front_type::FrontType;
use crate::weather_period::period_channels::{
	FogQuality, FogTint, NaturalValues, Override, PeriodOverrides, period_overrides,
};
use crate::weather_period::period_generation::{FrontTick, WorldWeather, period_for_front};
use crate::weather_period::running_period::StageChange;
use crate::weather_period::weather_event::{PeriodRef, WeatherEvent, WeatherEventKind};

/// The winter season id: in it a period's cold turns the precipitation to snow (WP11).
const WINTER_ID: u8 = 5;
const MINUTES_PER_HOUR: f64 = 60.0;
const MINUTE_ROUNDING: f64 = 1e-6;
/// The sandbox `ClimateCycle` value of natural weather and of "no weather".
const NATURAL_CYCLE: u8 = 1;
const NO_WEATHER_CYCLE: u8 = 2;

/// The channels a period writes, so that switching it off touches nothing else.
const PERIOD_CHANNELS: [FloatChannelId; 10] = [
	FloatChannelId::PrecipitationIntensity,
	FloatChannelId::CloudIntensity,
	FloatChannelId::GlobalLightIntensity,
	FloatChannelId::Desaturation,
	FloatChannelId::Temperature,
	FloatChannelId::Ambient,
	FloatChannelId::DaylightStrength,
	FloatChannelId::WindIntensity,
	FloatChannelId::WindAngleIntensity,
	FloatChannelId::FogIntensity,
];

impl ClimateManager {
	pub(super) fn run_weather(
		&mut self,
		reading: &ClockReading,
		natural: &NaturalClimate,
	) {
		self.floats[FloatChannelId::Temperature.index()].set_internal(natural.temperature as f32);
		self.snow.set_internal(natural.temperature < 0.0);
		if self.generation_enabled && self.settings.climate_cycle == NATURAL_CYCLE {
			self.update_forecast(reading);
			self.test_front(reading, natural);
		}
		self.update_period(reading, natural);
		self.apply_cycle_overrides();
		self.front_wind_angle_degrees = natural.wind_angle_degrees as f32;
		self.previous_final_temperature = self.value(FloatChannelId::Temperature);
		self.previous_tick_age = Some(reading.age_hours);
	}

	pub(super) fn world_weather(&self) -> WorldWeather {
		WorldWeather {
			offsets: self.offsets,
			rain_option: self.settings.rain,
			calendar: self.settings.day_calendar,
		}
	}

	pub(super) fn clock_moment(reading: &ClockReading) -> ClockMoment {
		let hour = reading.hour_of_day.floor();
		let minute = ((reading.hour_of_day - hour) * MINUTES_PER_HOUR + MINUTE_ROUNDING).floor();
		ClockMoment {
			year: reading.date.year,
			month: reading.date.month,
			day: reading.date.day + 1,
			hour: hour as i32,
			minute: minute as i32,
		}
	}

	/// Makes the forecast of a world at its start, as the manager's first update would, so that the forecast's weather events wait for the loop before
	/// the first update (the stock makes it while the map loads, live-start LS8 step 7). Does nothing when the weather generator is off or the cycle is
	/// not natural, or when the forecast of this date exists.
	pub fn make_forecast_at_start(
		&mut self,
		reading: &ClockReading,
	) {
		if self.generation_enabled && self.settings.climate_cycle == NATURAL_CYCLE {
			self.update_forecast(reading);
		}
	}

	/// WP14: the forecast is made when the world starts and shifted at every day change.
	fn update_forecast(
		&mut self,
		reading: &ClockReading,
	) {
		if self.last_forecast_date == Some(reading.date) {
			return;
		}
		let basis = ForecastBasis {
			world: self.world_weather(),
			temperature_setting: self.settings.temperature,
			today: reading.date,
			today_midnight_age: reading.age_hours - reading.hour_of_day,
		};
		let mut events = std::mem::take(&mut self.weather_events);
		if self.last_forecast_date.is_none() {
			self.forecaster.build(&basis, &mut events);
		} else {
			self.forecaster.shift_one_day(&basis, &mut events);
		}
		self.weather_events = events;
		self.last_forecast_date = Some(reading.date);
	}

	/// WP1 and WP3: at the first tick of each game hour, a change of the air mass's sign passes a front; it starts a period when none runs.
	fn test_front(
		&mut self,
		reading: &ClockReading,
		natural: &NaturalClimate,
	) {
		let hour = reading.age_hours.floor() as i64;
		if self.last_front_hour == Some(hour) {
			return;
		}
		self.last_front_hour = Some(hour);
		let new_front = FrontType::of_air_mass(natural.air_mass as f32);
		if new_front == self.front {
			return;
		}
		let old_front = std::mem::replace(&mut self.front, new_front);
		if self.weather.is_running() {
			return;
		}
		let tick = FrontTick {
			age_hours: reading.age_hours,
			moment: Self::clock_moment(reading),
			wind_angle_degrees: self.front_wind_angle_degrees,
		};
		let season = day_season(reading.date, self.settings.temperature);
		if let Some(period) = period_for_front(old_front, &self.world_weather(), &tick, &season) {
			self.begin_period(period);
		}
	}

	pub(super) fn begin_period(
		&mut self,
		period: crate::weather_period::running_period::WeatherPeriod,
	) {
		self.weather = period;
		self.weather.begin();
		self.queue_event(WeatherEventKind::PeriodStart);
	}

	pub(super) fn queue_event(
		&mut self,
		kind: WeatherEventKind,
	) {
		self.weather_events.push(WeatherEvent {
			kind,
			period: PeriodRef::Real,
		});
	}

	/// WP7: a stage that is over gives way to the next; WP10: a running period writes its overrides.
	fn update_period(
		&mut self,
		reading: &ClockReading,
		natural: &NaturalClimate,
	) {
		let age = reading.age_hours;
		if !self.weather.is_running() {
			self.clear_period_overrides();
			return;
		}
		// The end of a stage is noticed one tick after the age passed it (measured: each stage lasts 1 to 2 ticks longer than its length).
		let age_one_tick_ago = self.previous_tick_age.unwrap_or(age);
		if self.weather.stage_is_over(age_one_tick_ago) {
			self.queue_event(WeatherEventKind::PeriodStage);
			if self.weather.change_stage(age) == StageChange::Ended {
				self.clear_period_overrides();
				return;
			}
			self.start_thunder_for_stage(age);
		}
		self.weather.update_values(age);
		let natural_values = NaturalValues {
			night_strength: natural.night_strength as f32,
			cloud_intensity: self.floats[FloatChannelId::CloudIntensity.index()].internal(),
			temperature: self.floats[FloatChannelId::Temperature.index()].internal(),
		};
		let overrides = period_overrides(
			&self.weather,
			age,
			&natural_values,
			FogQuality(self.settings.fog_quality),
		);
		self.apply_period_overrides(&overrides);
		self.force_winter_snow(reading);
	}

	fn apply_period_overrides(
		&mut self,
		overrides: &PeriodOverrides,
	) {
		self.period_overrides_applied = true;
		let set = |channel: &mut FloatChannel, wanted: Option<Override>| match wanted {
			Some(Override {
				value,
				share,
			}) => {
				channel.set_override(value, share);
				channel.set_override_enabled(true);
			}
			None => channel.set_override_enabled(false),
		};
		let floats = &mut self.floats;
		set(&mut floats[FloatChannelId::PrecipitationIntensity.index()], overrides.precipitation);
		set(&mut floats[FloatChannelId::CloudIntensity.index()], overrides.cloud);
		set(
			&mut floats[FloatChannelId::GlobalLightIntensity.index()],
			overrides.global_light_intensity,
		);
		set(&mut floats[FloatChannelId::Desaturation.index()], overrides.desaturation);
		set(&mut floats[FloatChannelId::Temperature.index()], overrides.temperature);
		set(&mut floats[FloatChannelId::Ambient.index()], overrides.light_strength);
		set(&mut floats[FloatChannelId::DaylightStrength.index()], overrides.light_strength);
		set(&mut floats[FloatChannelId::WindIntensity.index()], overrides.wind_intensity);
		set(
			&mut floats[FloatChannelId::WindAngleIntensity.index()],
			overrides.wind_angle_intensity,
		);
		set(&mut floats[FloatChannelId::FogIntensity.index()], overrides.fog);
		self.apply_colour_overrides(overrides);
	}

	fn apply_colour_overrides(
		&mut self,
		overrides: &PeriodOverrides,
	) {
		match overrides.global_light_colour {
			Some((tint, share)) => {
				let colour = self.color(tint.slot());
				self.global_light.set_override(colour, share);
				self.global_light.set_override_enabled(true);
			}
			None => self.global_light.set_override_enabled(false),
		}
		match overrides.fog_tint {
			Some((tint, share)) => {
				let slot = match tint {
					FogTint::Storm => ColorSlot::FogTintStorm,
					FogTint::Tropical => ColorSlot::FogTintTropical,
				};
				let colour = self.color(slot);
				self.new_fog.set_override(colour, share);
				self.new_fog.set_override_enabled(true);
			}
			None => self.new_fog.set_override_enabled(false),
		}
	}

	/// WP11: while a period runs, a final temperature below 0 in winter makes the precipitation snow.
	fn force_winter_snow(
		&mut self,
		reading: &ClockReading,
	) {
		let winter = day_season(reading.date, self.settings.temperature).id == WINTER_ID;
		let forced = winter && self.previous_final_temperature < 0.0;
		self.snow.set_override(true);
		self.snow.set_override_enabled(forced);
	}

	/// The period is over (or never ran): the channels it wrote go back to the natural values.
	pub(super) fn clear_period_overrides(&mut self) {
		if !self.period_overrides_applied {
			return;
		}
		self.period_overrides_applied = false;
		for id in PERIOD_CHANNELS {
			self.floats[id.index()].set_override_enabled(false);
		}
		self.global_light.set_override_enabled(false);
		self.new_fog.set_override_enabled(false);
		self.snow.set_override_enabled(false);
	}

	/// SB-W3: with the climate cycle at 2 ("no weather") precipitation and wind are held at 0.
	// pzr:dev D760 the climate cycles 3 to 6 (endless rain, storm, snow, blizzard) and the fog cycle 3 (endless fog) are not built: natural weather runs
	fn apply_cycle_overrides(&mut self) {
		if self.settings.climate_cycle != NO_WEATHER_CYCLE {
			return;
		}
		for id in [FloatChannelId::PrecipitationIntensity, FloatChannelId::WindIntensity] {
			let channel = &mut self.floats[id.index()];
			channel.set_override(0.0, 1.0);
			channel.set_override_enabled(true);
		}
	}
}
