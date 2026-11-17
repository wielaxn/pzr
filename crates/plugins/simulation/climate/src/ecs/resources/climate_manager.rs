//! The climate manager: the world's climate channels, the colours the shipped scripts fill in, and the weather period, updated once a game
//! minute (spec calendar-climate Part 2, live-start LS18).
//!
//! Every channel reads 0 until the first update, which the game does when its screen is entered; after it the natural channels follow the
//! clock, one update for each game minute. The update fires `OnClimateTick` in the original; here it counts a tick that the loop takes with
//! [`ClimateManager::take_minute_tick`] and fires.

use std::collections::HashMap;

use pz_core::{CalendarDate, WorldRng};

use crate::forecast::forecaster::Forecaster;
use crate::logic::moon_phase::{moon_float, moon_phase_index};
use crate::logic::natural_climate::{NaturalClimate, NaturalInputs, natural_climate};
use crate::logic::noise_offsets::NoiseOffsets;
use crate::logic::season_day::SeasonDay;
use crate::logic::season_fit::season_day;
use crate::logic::temperature_setting::TemperatureRange;
use crate::logic::tunables::WIND_KPH_PER_INTENSITY;
use crate::puddles::puddle_values::Puddles;
use crate::snow::snow_ground::SnowGround;
use crate::thunder::thunder_event::ThunderEvent;
use crate::thunder::thunder_storm::ThunderStorm;
use crate::thunder::thunder_world::ThunderWorld;
use crate::types::bool_channel::BoolChannel;
use crate::types::climate_settings::ClimateSettings;
use crate::types::clock_reading::ClockReading;
use crate::types::color_channel::ColorChannel;
use crate::types::color_info::ColorInfo;
use crate::types::color_slot::ColorSlot;
use crate::types::float_channel::FloatChannel;
use crate::types::float_channel_id::{FLOAT_CHANNEL_COUNT, FloatChannelId};
use crate::types::rgba::Rgba;
use crate::types::season_colour_key::SeasonColourKey;
use crate::weather_period::front_type::FrontType;
use crate::weather_period::running_period::WeatherPeriod;
use crate::weather_period::weather_event::WeatherEvent;

mod sky_tick;
mod script_changes;
mod snow_tick;
mod thunder_tick;
mod weather_commands;
mod weather_tick;

/// The stream of the world's seed that the noise offsets are drawn from.
const OFFSET_STREAM: u64 = 0x0063_6c69_6d61_7465;
/// The stream of the world's seed that thunder is drawn from, and the seed of a manager made without one.
const THUNDER_STREAM: u64 = 0x0074_6875_6e64_6572;
const THUNDER_DEFAULT_SEED: u64 = 0x7468_756e;

/// The channels the sky light is made from.
const LIGHT_CHANNELS: [FloatChannelId; 3] =
	[FloatChannelId::Ambient, FloatChannelId::NightStrength, FloatChannelId::DaylightStrength];

/// The world's climate.
#[derive(Debug, Clone)]
pub struct ClimateManager {
	offsets: NoiseOffsets,
	settings: ClimateSettings,
	floats: [FloatChannel; FLOAT_CHANNEL_COUNT],
	snow: BoolChannel,
	global_light: ColorChannel,
	new_fog: ColorChannel,
	colors: [ColorInfo; ColorSlot::ALL.len()],
	season_colours: HashMap<SeasonColourKey, Rgba>,
	weather: WeatherPeriod,
	front: FrontType,
	last_front_hour: Option<i64>,
	/// The natural wind direction of the previous tick: the front wind a period that starts now takes (WP4).
	front_wind_angle_degrees: f32,
	previous_final_temperature: f32,
	previous_tick_age: Option<f64>,
	period_overrides_applied: bool,
	generation_enabled: bool,
	weather_events: Vec<WeatherEvent>,
	forecaster: Forecaster,
	last_forecast_date: Option<CalendarDate>,
	thunder: ThunderStorm,
	thunder_world: ThunderWorld,
	thunder_events: Vec<ThunderEvent>,
	snow_ground: SnowGround,
	last_snow_hour: Option<i64>,
	force_snow: bool,
	puddles: Puddles,
	fog_day: Option<(CalendarDate, crate::fog::fog_day::FogDay)>,
	colour_season: Option<(CalendarDate, u8, f32)>,
	view_distance_range: (f32, f32),
	air_mass: f32,
	air_mass_temperature: f32,
	base_temperature: f32,
	wind_angle_degrees: f32,
	windspeed_kph: f32,
	last_minute_stamp: Option<i64>,
	clock_one_tick_ago: Option<ClockReading>,
	minute_ticks: u32,
}

impl ClimateManager {
	/// A manager that has not been updated: every channel reads 0.
	pub fn new(offsets: NoiseOffsets) -> ClimateManager {
		ClimateManager {
			offsets,
			settings: ClimateSettings::default(),
			floats: FloatChannelId::ALL.map(FloatChannel::new),
			snow: BoolChannel::default(),
			global_light: ColorChannel::default(),
			new_fog: ColorChannel::default(),
			colors: [ColorInfo::default(); ColorSlot::ALL.len()],
			season_colours: HashMap::new(),
			weather: WeatherPeriod::default(),
			front: FrontType::None,
			last_front_hour: None,
			front_wind_angle_degrees: 0.0,
			previous_final_temperature: 0.0,
			previous_tick_age: None,
			period_overrides_applied: false,
			generation_enabled: true,
			weather_events: Vec::new(),
			forecaster: Forecaster::default(),
			last_forecast_date: None,
			thunder: ThunderStorm::new(THUNDER_DEFAULT_SEED),
			thunder_world: ThunderWorld::default(),
			thunder_events: Vec::new(),
			snow_ground: SnowGround::default(),
			last_snow_hour: None,
			force_snow: false,
			puddles: Puddles::default(),
			fog_day: None,
			colour_season: None,
			view_distance_range: (0.0, 0.0),
			air_mass: 0.0,
			air_mass_temperature: 0.0,
			base_temperature: 0.0,
			wind_angle_degrees: 0.0,
			windspeed_kph: 0.0,
			last_minute_stamp: None,
			clock_one_tick_ago: None,
			minute_ticks: 0,
		}
	}

	/// A manager whose noise offsets are drawn from the world's seed (C1).
	pub fn from_seed(seed: u64) -> ClimateManager {
		let mut rng = WorldRng::for_stream(seed, OFFSET_STREAM);
		let mut manager = ClimateManager::new(NoiseOffsets::draw(&mut rng));
		manager.thunder = ThunderStorm::new(WorldRng::for_stream(seed, THUNDER_STREAM).next_u64());
		manager
	}

	pub fn offsets(&self) -> NoiseOffsets {
		self.offsets
	}

	pub fn settings(&self) -> ClimateSettings {
		self.settings
	}

	pub fn set_settings(
		&mut self,
		settings: ClimateSettings,
	) {
		self.settings = settings;
	}

	/// Whether the manager has done its first update.
	pub fn is_updated(&self) -> bool {
		self.last_minute_stamp.is_some()
	}

	pub fn float(
		&self,
		id: FloatChannelId,
	) -> &FloatChannel {
		&self.floats[id.index()]
	}

	pub fn float_mut(
		&mut self,
		id: FloatChannelId,
	) -> &mut FloatChannel {
		&mut self.floats[id.index()]
	}

	/// The value a getter answers for a channel.
	pub fn value(
		&self,
		id: FloatChannelId,
	) -> f32 {
		self.float(id).final_value()
	}

	pub fn snow(&self) -> &BoolChannel {
		&self.snow
	}

	pub fn snow_mut(&mut self) -> &mut BoolChannel {
		&mut self.snow
	}

	pub fn global_light(&self) -> &ColorChannel {
		&self.global_light
	}

	pub fn global_light_mut(&mut self) -> &mut ColorChannel {
		&mut self.global_light
	}

	pub fn new_fog(&self) -> &ColorChannel {
		&self.new_fog
	}

	pub fn new_fog_mut(&mut self) -> &mut ColorChannel {
		&mut self.new_fog
	}

	pub fn color(
		&self,
		slot: ColorSlot,
	) -> ColorInfo {
		self.colors[slot.index()]
	}

	pub fn color_mut(
		&mut self,
		slot: ColorSlot,
	) -> &mut ColorInfo {
		&mut self.colors[slot.index()]
	}

	/// Keeps a seasonal light colour a script handed over.
	pub fn set_season_colour(
		&mut self,
		key: SeasonColourKey,
		colour: Rgba,
	) {
		self.season_colours.insert(key, colour);
	}

	pub fn season_colour(
		&self,
		key: SeasonColourKey,
	) -> Option<Rgba> {
		self.season_colours.get(&key).copied()
	}

	pub fn weather(&self) -> &WeatherPeriod {
		&self.weather
	}

	pub fn thunder(&self) -> &ThunderStorm {
		&self.thunder
	}

	/// Tells the storm where the map and the players are (cloud units); the loop sets it before a storm stage can begin.
	pub fn set_thunder_world(
		&mut self,
		world: ThunderWorld,
	) {
		self.thunder_world = world;
	}

	/// The thunder events since the last call, for `OnThunderEvent` and the sky's flash.
	pub fn take_thunder_events(&mut self) -> Vec<ThunderEvent> {
		std::mem::take(&mut self.thunder_events)
	}

	pub fn snow_ground(&self) -> &SnowGround {
		&self.snow_ground
	}

	pub fn puddles(&self) -> &Puddles {
		&self.puddles
	}

	pub fn puddles_mut(&mut self) -> &mut Puddles {
		&mut self.puddles
	}

	pub fn forecaster(&self) -> &Forecaster {
		&self.forecaster
	}

	/// The front the air mass is in now (`0` before the first hour tick of a new world).
	pub fn front(&self) -> FrontType {
		self.front
	}

	/// Whether the weather generator runs (`getEnabledWeatherGeneration`); a client of a multiplayer game does not.
	pub fn is_weather_generation_enabled(&self) -> bool {
		self.generation_enabled
	}

	pub fn set_weather_generation_enabled(
		&mut self,
		enabled: bool,
	) {
		self.generation_enabled = enabled;
	}

	/// The weather events queued since the last call, in the order they happened; the loop fires them as Lua events.
	pub fn take_weather_events(&mut self) -> Vec<WeatherEvent> {
		std::mem::take(&mut self.weather_events)
	}

	pub fn air_mass(&self) -> f32 {
		self.air_mass
	}

	pub fn air_mass_temperature(&self) -> f32 {
		self.air_mass_temperature
	}

	pub fn base_temperature(&self) -> f32 {
		self.base_temperature
	}

	pub fn wind_angle_degrees(&self) -> f32 {
		self.wind_angle_degrees
	}

	/// The wind's speed in km/h (T4). It follows the wind intensity at a climate tick, so an admin wind shows only after the next tick.
	/// The shortest and longest view distance in squares (`getViewDistMin` and `getViewDistMax`).
	pub fn view_distance_range(&self) -> (f32, f32) {
		self.view_distance_range
	}

	pub fn windspeed_kph(&self) -> f32 {
		self.windspeed_kph
	}

	/// Whether it rains: precipitation falls and is not snow.
	pub fn is_raining(&self) -> bool {
		self.value(FloatChannelId::PrecipitationIntensity) > 0.0 && !self.is_snowing()
	}

	/// Whether it snows: precipitation falls as snow.
	pub fn is_snowing(&self) -> bool {
		self.value(FloatChannelId::PrecipitationIntensity) > 0.0 && self.snow.final_value()
	}

	/// The season's values for the day `offset_days` from `date` under the world's `Temperature` setting (C3).
	pub fn season_day(
		&self,
		date: CalendarDate,
		offset_days: i32,
	) -> SeasonDay {
		season_day(date, offset_days, TemperatureRange::for_setting(self.settings.temperature))
	}

	/// The moon's float on a date.
	pub fn moon_float(
		&self,
		date: CalendarDate,
	) -> f32 {
		moon_float(moon_phase_index(date))
	}

	/// Works when the clock's minute stamp has changed since the last update (always at the first): the natural channels follow the clock.
	/// Answers whether it worked; a tick is then waiting for the loop.
	// pzr:dev D285 OnClimateTick is fired by the loop after the climate stage (take_minute_tick), not inside the update; a script's own update call queues it
	pub fn update(
		&mut self,
		reading: &ClockReading,
	) -> bool {
		let stamp = reading.minute_stamp();
		if self.last_minute_stamp == Some(stamp) {
			return false;
		}
		self.last_minute_stamp = Some(stamp);
		let fog = self.fog_for(reading);
		let natural = self.natural_at(reading, fog.fog);
		self.take_natural_values(&natural);
		self.apply_fog_to_natural(&fog, &natural);
		self.run_weather(reading, &natural);
		self.finish_sky(reading, &natural, &fog);
		self.run_snow(reading);
		self.minute_ticks += 1;
		true
	}

	fn natural_at(
		&self,
		reading: &ClockReading,
		fog_intensity: f64,
	) -> NaturalClimate {
		natural_climate(&NaturalInputs {
			offsets: self.offsets,
			age_hours: reading.age_hours,
			hour_of_day: reading.hour_of_day,
			today: self.season_day(reading.date, 0),
			tomorrow: self.season_day(reading.date, 1),
			rain_option: self.settings.rain,
			fog_intensity,
		})
	}

	fn take_natural_values(
		&mut self,
		natural: &NaturalClimate,
	) {
		let mut set =
			|id: FloatChannelId, value: f64| self.floats[id.index()].set_internal(value as f32);
		set(FloatChannelId::Temperature, natural.temperature);
		set(FloatChannelId::Humidity, natural.humidity);
		set(FloatChannelId::WindIntensity, natural.wind_intensity);
		set(FloatChannelId::WindAngleIntensity, natural.wind_angle_intensity);
		set(FloatChannelId::CloudIntensity, natural.cloud_intensity);
		set(FloatChannelId::NightStrength, natural.night_strength);
		set(FloatChannelId::DaylightStrength, natural.daylight_strength);
		set(FloatChannelId::Ambient, natural.daylight_strength);
		self.air_mass = natural.air_mass as f32;
		self.air_mass_temperature = natural.air_mass_temperature as f32;
		self.base_temperature = natural.base_temperature as f32;
		self.windspeed_kph =
			self.value(FloatChannelId::WindIntensity) * WIND_KPH_PER_INTENSITY as f32;
	}

	/// The update of one tick of the simulation: the climate sees the clock as the previous tick left it, because the original updates the
	/// climate before it moves the clock (live-start LS21 steps 3 and 8), so a game minute's tick comes one update after the minute turned.
	pub fn update_in_tick(
		&mut self,
		now: ClockReading,
	) -> bool {
		let seen = self.clock_one_tick_ago.replace(now).unwrap_or(now);
		self.update(&seen)
	}

	/// Whether a climate tick is waiting for the loop to fire `OnClimateTick`; takes it.
	pub fn take_minute_tick(&mut self) -> bool {
		let waiting = self.minute_ticks > 0;
		self.minute_ticks = 0;
		waiting
	}

	/// The channels the sky light reads, as the renderer's scene overrides name them (`FLOAT_AMBIENT`, `FLOAT_NIGHT_STRENGTH`,
	/// `FLOAT_DAYLIGHT_STRENGTH`; spec lighting-sky LS1): the loop's frame glue hands them to the renderer instead of the clear-day stand-in.
	pub fn light_inputs(&self) -> [(&'static str, f32); 3] {
		LIGHT_CHANNELS.map(|id| (id.constant_name(), self.value(id)))
	}

	/// Switches the admin and override controls of every channel off (`resetOverrides` and `resetAdmin`).
	pub fn reset_controls(&mut self) {
		self.floats.iter_mut().for_each(FloatChannel::reset_controls);
		self.snow.reset_controls();
	}
}
