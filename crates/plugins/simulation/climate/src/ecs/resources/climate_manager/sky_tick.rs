//! What the manager does for the sky at each tick: the day's fog on the natural channels, and after the weather period has written its
//! overrides, the global light, the view distance and the wind's direction (spec weather WP15 to WP18).

use std::collections::HashMap;

use pz_core::CalendarDate;

use super::ClimateManager;
use crate::fog::fog_day::{FogDay, fog_of_day};
use crate::fog::fog_hour::{FogHour, cosine_weight, fog_ceiling, fog_hour};
use crate::global_light::light_colour::{
	FixedColours, LightColourInputs, SeasonColours, global_light_colour,
};
use crate::global_light::light_intensity::{LightIntensityInputs, global_light_intensity};
use crate::logic::natural_climate::{NaturalClimate, air_mass_period};
use crate::logic::season_of_date::season_on;
use crate::logic::simplex_noise::simplex_noise;
use crate::logic::view_distance::view_distance;
use crate::logic::wind_angle::wind_angle_degrees;
use crate::types::clock_reading::ClockReading;
use crate::types::color_info::ColorInfo;
use crate::types::color_slot::ColorSlot;
use crate::types::float_channel_id::FloatChannelId;
use crate::types::rgba::Rgba;
use crate::types::season_colour_key::{DayPart, SeasonColourKey};
use crate::weather_period::period_request::FrontDate;
use crate::weather_period::stage_kind::StageKind;

/// The fog day's air-mass reading is taken at the date's first poll plus noon less 48 hours (WP15).
const FOG_AIR_MASS_LEAD_HOURS: f64 = 12.0 - 48.0;
/// The fog desaturates the picture toward this share of the day's fog ceiling: on the server, and on a client with the weather shader.
const FOG_DESATURATION_SERVER: f32 = 0.8;
const FOG_DESATURATION_CLIENT: f32 = 0.65;
/// The `FogCycle` value with no fog.
const NO_FOG_CYCLE: u8 = 2;
/// The colour of the new fog layer (WP18): the same outside and inside.
const NEW_FOG_COLOUR: Rgba = Rgba {
	red: 0.9,
	green: 0.9,
	blue: 0.95,
	alpha: 1.0,
};
const HIGHEST_FOG_QUALITY: u8 = 2;
/// The wind starts to push a moving character above this intensity.
const WIND_MOVEMENT_FROM: f32 = 0.15;
/// The radio's interference per unit of period strength, and in a storm (spec weather WP25).
const INTERFERENCE_SHARE: f32 = 0.35;
const STORM_INTERFERENCE_SHARE: f32 = 0.7;

/// The seasonal light colours of one side, read from the manager's table.
struct SeasonTable<'a> {
	colours: &'a HashMap<SeasonColourKey, Rgba>,
	exterior: bool,
}

impl SeasonColours for SeasonTable<'_> {
	fn colour(
		&self,
		part: DayPart,
		sky: i32,
		season: i32,
	) -> Rgba {
		let key = SeasonColourKey {
			part,
			sky,
			season,
			exterior: self.exterior,
		};
		self.colours.get(&key).copied().unwrap_or_default()
	}
}

impl ClimateManager {
	/// The fog of the tick: the day's roll, cached for the date, and its value at the clock hour.
	pub(super) fn fog_for(
		&mut self,
		reading: &ClockReading,
	) -> FogHour {
		if self.settings.fog_cycle == NO_FOG_CYCLE {
			return FogHour::default();
		}
		let today = self.season_day(reading.date, 0);
		let day = self.fog_day_of(reading, &today);
		fog_hour(&day, reading.hour_of_day, today.dawn, self.settings.fog_quality)
	}

	fn fog_day_of(
		&mut self,
		reading: &ClockReading,
		today: &crate::logic::season_day::SeasonDay,
	) -> FogDay {
		if let Some((_, day)) = self.fog_day.filter(|(date, _)| *date == reading.date) {
			return day;
		}
		let midnight_age = reading.age_hours - reading.hour_of_day;
		let period = air_mass_period(self.settings.rain);
		let air_reading =
			simplex_noise(self.offsets.a, (midnight_age + FOG_AIR_MASS_LEAD_HOURS) / period) as f32;
		let date = FrontDate {
			year: reading.date.year,
			month: reading.date.month,
			day: reading.date.day + 1,
		};
		let day = fog_of_day(
			date,
			self.offsets,
			today.mean_temperature as f32,
			today.dawn as f32,
			air_reading,
		);
		self.fog_day = Some((reading.date, day));
		day
	}

	/// WP15: the day's fog is the natural fog channel, lowers the natural cloud and desaturates the picture.
	pub(super) fn apply_fog_to_natural(
		&mut self,
		fog: &FogHour,
		natural: &NaturalClimate,
	) {
		let reach = fog.reach;
		let day = self.fog_day.map(|(_, day)| day).unwrap_or_default();
		let ceiling = fog_ceiling(day.strength, self.settings.fog_quality) as f32;
		let desaturation = ceiling * self.fog_desaturation_share() * cosine_weight(reach) as f32;
		let set = |manager: &mut ClimateManager, id: FloatChannelId, value: f64| {
			manager.floats[id.index()].set_internal(value as f32);
		};
		set(self, FloatChannelId::FogIntensity, fog.fog);
		set(self, FloatChannelId::CloudIntensity, natural.cloud_intensity * (1.0 - reach));
		set(self, FloatChannelId::Desaturation, f64::from(desaturation));
	}

	fn fog_desaturation_share(&self) -> f32 {
		let client =
			self.settings.client_weather_shader && self.settings.fog_quality < HIGHEST_FOG_QUALITY;
		if client {
			FOG_DESATURATION_CLIENT
		} else {
			FOG_DESATURATION_SERVER
		}
	}

	/// After the period's overrides: the global light, the new fog colour, the view distance and the wind's direction.
	pub(super) fn finish_sky(
		&mut self,
		reading: &ClockReading,
		natural: &NaturalClimate,
		fog: &FogHour,
	) {
		let today = self.season_day(reading.date, 0);
		let intensity = global_light_intensity(&LightIntensityInputs {
			hour: reading.hour_of_day as f32,
			dawn: today.dawn as f32,
			dusk: today.dusk as f32,
			high_noon: today.high_noon as f32,
			daylight: natural.daylight_strength as f32,
			night_strength: natural.night_strength as f32,
			fog_reach: fog.reach as f32,
			client_shader: self.settings.client_weather_shader,
		});
		self.floats[FloatChannelId::GlobalLightIntensity.index()].set_internal(intensity);
		self.set_global_light_colour(reading, natural, fog);
		self.new_fog.set_internal(ColorInfo {
			exterior: NEW_FOG_COLOUR,
			interior: NEW_FOG_COLOUR,
		});
		let view = view_distance(
			self.value(FloatChannelId::DaylightStrength),
			self.value(FloatChannelId::FogIntensity),
		);
		self.floats[FloatChannelId::ViewDistance.index()].set_internal(view.view);
		self.view_distance_range = (view.min, view.max);
		self.wind_angle_degrees =
			wind_angle_degrees(self.value(FloatChannelId::WindAngleIntensity));
	}

	/// The season id and progress the colours read: the date's own place and how far through its season it is (the colours lag the manager's
	/// season object, which reads the next day's place, by a day; spec weather WP18).
	fn season_for_colour(
		&mut self,
		date: CalendarDate,
	) -> (u8, f32) {
		if let Some((_, id, progress)) = self.colour_season.filter(|(cached, _, _)| *cached == date)
		{
			return (id, progress);
		}
		let (id, progress) = season_on(date, 0, self.settings.temperature)
			.map_or((2, 0.0), |place| (place.id, place.day as f32 / place.length as f32));
		self.colour_season = Some((date, id, progress));
		(id, progress)
	}

	/// The season id and progress of the manager's season object: the next day's place (`getSeasonId`, `getSeasonProgression`).
	pub fn manager_season(
		&self,
		date: CalendarDate,
	) -> (u8, f32) {
		season_on(date, 1, self.settings.temperature)
			.map_or((2, 0.0), |place| (place.id, place.day as f32 / place.length as f32))
	}

	/// The wind's push on a moving character's speed: 0 below a wind of 0.15 (`getWindSpeedMovement`).
	pub fn wind_speed_movement(&self) -> f32 {
		let wind = self.value(FloatChannelId::WindIntensity);
		if wind < WIND_MOVEMENT_FROM {
			0.0
		} else {
			(wind - WIND_MOVEMENT_FROM) / (1.0 - WIND_MOVEMENT_FROM)
		}
	}

	/// The radio's interference: a share of the period's strength, more in a storm (`getWeatherInterference`).
	pub fn weather_interference(&self) -> f32 {
		let Some(stage) = self.weather.current_stage() else {
			return 0.0;
		};
		let share = if stage.kind.is_storm() || stage.kind == StageKind::TropicalStorm {
			STORM_INTERFERENCE_SHARE
		} else {
			INTERFERENCE_SHARE
		};
		share * self.weather.current_strength()
	}

	fn set_global_light_colour(
		&mut self,
		reading: &ClockReading,
		natural: &NaturalClimate,
		fog: &FogHour,
	) {
		let (season_id, season_progress) = self.season_for_colour(reading.date);
		let today = self.season_day(reading.date, 0);
		let moon = self.moon_float(reading.date);
		let inputs = LightColourInputs {
			hour: reading.hour_of_day as f32,
			dawn: today.dawn as f32,
			dusk: today.dusk as f32,
			high_noon: today.high_noon as f32,
			season_id,
			season_progress,
			air_mass_temperature: natural.air_mass_temperature as f32,
			wind: natural.wind_intensity as f32,
			night_strength: natural.night_strength as f32,
			moon_float: moon,
			fog: fog.fog as f32,
		};
		let side = |manager: &ClimateManager, exterior: bool| {
			let pick = |slot: ColorSlot| {
				let colour = manager.color(slot);
				if exterior {
					colour.exterior
				} else {
					colour.interior
				}
			};
			let fixed = FixedColours {
				fog: pick(manager.fog_colour_slot()),
				night_without_moon: pick(ColorSlot::NightNoMoon),
				night_with_moon: pick(ColorSlot::NightMoon),
			};
			let table = SeasonTable {
				colours: &manager.season_colours,
				exterior,
			};
			global_light_colour(&table, &fixed, &inputs)
		};
		let colour = ColorInfo {
			exterior: side(self, true),
			interior: side(self, false),
		};
		self.global_light.set_internal(colour);
	}

	/// The fog colour this program blends the light toward: the plain one at the highest quality, the new one on a client with the shader.
	fn fog_colour_slot(&self) -> ColorSlot {
		if self.settings.fog_quality >= HIGHEST_FOG_QUALITY {
			ColorSlot::Fog
		} else if self.settings.client_weather_shader {
			ColorSlot::FogNew
		} else {
			ColorSlot::FogLegacy
		}
	}
}
