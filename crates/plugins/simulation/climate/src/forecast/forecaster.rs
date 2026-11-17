//! The forecaster (`getClimateForecaster()`, spec weather WP14): 40 day forecasts, made when the world starts and shifted at every day change.
//! A day forecast runs the real generator on a dummy period, so a forecast period is exactly the real period that will start then.

use std::collections::VecDeque;

use pz_core::CalendarDate;

use super::day_forecast::DayForecast;
use super::forecast_value::ForecastValue;
use crate::fog::fog_day::{FogDay, fog_of_day};
use crate::fog::fog_hour::fog_hour;
use crate::logic::day_calendar::{ClockMoment, date_after_days};
use crate::logic::day_season::day_season;
use crate::logic::natural_climate::{
	NaturalClimate, NaturalInputs, air_mass, air_mass_period, natural_climate, wind_angle_degrees,
};
use crate::logic::season_day::SeasonDay;
use crate::logic::season_fit::season_day;
use crate::logic::simplex_noise::simplex_noise;
use crate::logic::temperature_setting::TemperatureRange;
use crate::weather_period::front_type::FrontType;
use crate::weather_period::period_generation::{FrontTick, WorldWeather, period_for_front};
use crate::weather_period::period_request::FrontDate;
use crate::weather_period::running_period::WeatherPeriod;
use crate::weather_period::stage_kind::StageKind;
use crate::weather_period::weather_event::{PeriodRef, WeatherEvent, WeatherEventKind};

/// The days of the forecast before today and after it.
pub const DAYS_BACK: i32 = 10;
pub const DAYS_AHEAD: i32 = 29;
const HOURS_PER_DAY: i32 = 24;
/// The air-mass reading of a fog day's duration is taken at the day's first poll plus noon less 48 hours (WP15).
const FOG_AIR_MASS_LEAD_HOURS: f64 = 12.0 - 48.0;
const MILD_STAGE_TEMPERATURE_CHANGE: f32 = -1.75;
const MILD_STAGE_CLOUD_BASE: f32 = 0.35;
const WIND_COLD_DEGREES_PER_POWER: f32 = 7.0;

/// What a day's forecast is made from: the world, and today.
#[derive(Debug, Clone, Copy)]
pub struct ForecastBasis {
	pub world: WorldWeather,
	pub temperature_setting: u8,
	pub today: CalendarDate,
	/// The world age of today's midnight.
	pub today_midnight_age: f64,
}

/// The hour of a forecast day the dummy generator is looking at.
#[derive(Clone, Copy)]
struct HourOfDay {
	date: CalendarDate,
	hour: i32,
	age: f64,
	offset: i32,
}

/// A dummy period that is still going.
#[derive(Debug, Clone)]
struct DummyRun {
	period: WeatherPeriod,
	end_age: f64,
}

/// The 40 day forecasts and the state of the dummy generator that made them.
#[derive(Debug, Clone, Default)]
pub struct Forecaster {
	days: VecDeque<DayForecast>,
	front: FrontType,
	running: Option<DummyRun>,
}

impl Forecaster {
	/// Whether the forecast has been made.
	pub fn is_made(&self) -> bool {
		!self.days.is_empty()
	}

	/// The forecast of the day `offset` days from today (-10 to 29).
	pub fn day(
		&self,
		offset: i32,
	) -> Option<&DayForecast> {
		usize::try_from(offset + DAYS_BACK).ok().and_then(|index| self.days.get(index))
	}

	pub fn days(&self) -> impl Iterator<Item = &DayForecast> {
		self.days.iter()
	}

	/// The array position of the first day from today on that has a weather start: 10 when today has one, -1 when none does.
	pub fn days_till_first_weather(&self) -> i32 {
		self.days()
			.filter(|day| day.offset >= 0)
			.find(|day| day.weather_starts)
			.map_or(-1, |day| DAYS_BACK + day.offset)
	}

	/// Makes all 40 days, 10 back and 29 ahead, from the world's start (the dummy front starts with no type).
	pub fn build(
		&mut self,
		basis: &ForecastBasis,
		events: &mut Vec<WeatherEvent>,
	) {
		*self = Forecaster::default();
		for offset in -DAYS_BACK..=DAYS_AHEAD {
			let day = self.make_day(basis, offset, events);
			self.days.push_back(day);
		}
	}

	/// Shifts the forecast by a day: the oldest day goes, a day 29 ahead of the new today is made. `basis` is the new today's.
	pub fn shift_one_day(
		&mut self,
		basis: &ForecastBasis,
		events: &mut Vec<WeatherEvent>,
	) {
		if !self.is_made() {
			self.build(basis, events);
			return;
		}
		self.days.pop_front();
		self.days.iter_mut().for_each(|day| day.offset -= 1);
		let day = self.make_day(basis, DAYS_AHEAD, events);
		self.days.push_back(day);
		// The stock fires a second stop for the recycled dummy on a day change (two stops a day, WP13).
		events.push(stop_event(DAYS_AHEAD));
	}

	fn make_day(
		&mut self,
		basis: &ForecastBasis,
		offset: i32,
		events: &mut Vec<WeatherEvent>,
	) -> DayForecast {
		let date = date_after_days(basis.today, offset);
		let midnight_age = basis.today_midnight_age + f64::from(offset) * f64::from(HOURS_PER_DAY);
		let (today, tomorrow) = season_days(date, basis.temperature_setting);
		let day_start_run = self.running.as_ref().map(|run| run.period.clone());
		let mut recorder = DayRecorder::new(date, offset, &today);
		let fog = fog_roll(basis, date, midnight_age, &today);
		for hour in 0..HOURS_PER_DAY {
			let age = midnight_age + f64::from(hour);
			let moment = HourOfDay {
				date,
				hour,
				age,
				offset,
			};
			self.maybe_start_period(basis, &moment, events, &mut recorder);
			let covering = self.stage_covering(age);
			let fog_now = fog_hour(&fog, f64::from(hour), today.dawn, 0).fog;
			let natural = natural_climate(&NaturalInputs {
				offsets: basis.world.offsets,
				age_hours: age,
				hour_of_day: f64::from(hour),
				today,
				tomorrow,
				rain_option: basis.world.rain_option,
				fog_intensity: fog_now,
			});
			recorder.record_hour(hour, &natural, covering, &today);
		}
		events.push(stop_event(offset));
		recorder.finish(
			fog,
			air_mass(&basis.world.offsets, midnight_age, basis.world.rain_option) as f32,
			&tomorrow,
			day_start_run.is_some(),
		)
	}

	/// The front test of WP1 on the dummy: a sign change at this hour, and no dummy period still running, lays out the front's period.
	fn maybe_start_period(
		&mut self,
		basis: &ForecastBasis,
		moment: &HourOfDay,
		events: &mut Vec<WeatherEvent>,
		recorder: &mut DayRecorder,
	) {
		let HourOfDay {
			date,
			hour,
			age,
			offset,
		} = *moment;
		if self.running.as_ref().is_some_and(|run| age >= run.end_age) {
			self.running = None;
			recorder.period_ended_at(hour);
		}
		let air = air_mass(&basis.world.offsets, age, basis.world.rain_option) as f32;
		let new_front = FrontType::of_air_mass(air);
		if new_front == self.front {
			return;
		}
		let old_front = std::mem::replace(&mut self.front, new_front);
		if self.running.is_some() {
			return;
		}
		let wind_angle_degrees =
			wind_angle_degrees(&basis.world.offsets, age - MINUTE_BEFORE_HOURS) as f32;
		let tick = FrontTick {
			age_hours: age,
			moment: ClockMoment {
				year: date.year,
				month: date.month,
				day: date.day + 1,
				hour,
				minute: 0,
			},
			wind_angle_degrees,
		};
		let season = day_season(date, basis.temperature_setting);
		let Some(period) = period_for_front(old_front, &basis.world, &tick, &season) else {
			return;
		};
		let end_age = period.stages().last().map_or(age, |stage| stage.end_age());
		recorder.starts_at(hour, period.clone());
		events.push(WeatherEvent {
			kind: WeatherEventKind::PeriodStart,
			period: PeriodRef::Forecast(offset),
		});
		self.running = Some(DummyRun {
			period,
			end_age,
		});
	}

	/// The stage of the running dummy period that covers the world age, with the period's front strength.
	fn stage_covering(
		&self,
		age: f64,
	) -> Option<(StageKind, f32)> {
		let run = self.running.as_ref()?;
		let stage = run
			.period
			.stages()
			.iter()
			.find(|stage| stage.start_age <= age && age < stage.end_age())?;
		Some((stage.kind, run.period.front_strength()))
	}
}

/// A game minute, in hours: the front wind is the one of the tick before the period starts.
const MINUTE_BEFORE_HOURS: f64 = 1.0 / 60.0;

fn stop_event(offset: i32) -> WeatherEvent {
	WeatherEvent {
		kind: WeatherEventKind::PeriodStop,
		period: PeriodRef::Forecast(offset),
	}
}

fn season_days(
	date: CalendarDate,
	temperature_setting: u8,
) -> (SeasonDay, SeasonDay) {
	let range = TemperatureRange::for_setting(temperature_setting);
	(season_day(date, 0, range), season_day(date, 1, range))
}

/// The day's fog roll, with the air-mass reading taken at the day's first poll (the midnight before it).
fn fog_roll(
	basis: &ForecastBasis,
	date: CalendarDate,
	midnight_age: f64,
	today: &SeasonDay,
) -> FogDay {
	let offsets = basis.world.offsets;
	let reading = simplex_noise(
		offsets.a,
		(midnight_age + FOG_AIR_MASS_LEAD_HOURS) / air_mass_period(basis.world.rain_option),
	) as f32;
	let date_for_roll = FrontDate {
		year: date.year,
		month: date.month,
		day: date.day + 1,
	};
	fog_of_day(date_for_roll, offsets, today.mean_temperature as f32, today.dawn as f32, reading)
}

/// Collects the 24 hourly values of a day and turns them into its forecast.
struct DayRecorder {
	date: CalendarDate,
	offset: i32,
	dawn: f64,
	dusk: f64,
	temperature: Vec<(f32, bool)>,
	humidity: Vec<(f32, bool)>,
	wind_direction: Vec<(f32, bool)>,
	wind_power: Vec<(f32, bool)>,
	cloudiness: Vec<(f32, bool)>,
	starts: Option<(i32, WeatherPeriod)>,
	stage_ids: Vec<i32>,
	/// The hour at which a running period ended during the day.
	ended_at: Option<i32>,
	flags: Flags,
}

#[derive(Default)]
struct Flags {
	snow: bool,
	heavy_rain: bool,
	storm: bool,
	tropical: bool,
	blizzard: bool,
}

impl DayRecorder {
	fn new(
		date: CalendarDate,
		offset: i32,
		today: &SeasonDay,
	) -> DayRecorder {
		DayRecorder {
			date,
			offset,
			dawn: today.dawn,
			dusk: today.dusk,
			temperature: Vec::new(),
			humidity: Vec::new(),
			wind_direction: Vec::new(),
			wind_power: Vec::new(),
			cloudiness: Vec::new(),
			starts: None,
			stage_ids: Vec::new(),
			ended_at: None,
			flags: Flags::default(),
		}
	}

	fn period_ended_at(
		&mut self,
		hour: i32,
	) {
		// A period that ended in the last hour of the day before is that day's end, not this day's.
		if hour > 0 {
			self.ended_at.get_or_insert(hour);
		}
	}

	fn starts_at(
		&mut self,
		hour: i32,
		period: WeatherPeriod,
	) {
		self.starts = Some((hour, period));
	}

	/// One hour: the natural values, changed by the stage of a dummy period that covers the hour.
	fn record_hour(
		&mut self,
		hour: i32,
		natural: &NaturalClimate,
		covering: Option<(StageKind, f32)>,
		today: &SeasonDay,
	) {
		let is_day = f64::from(hour) >= today.dawn && f64::from(hour) < today.dusk;
		let mut temperature = natural.temperature as f32;
		let mut wind = natural.wind_intensity as f32;
		let mut cloud = natural.cloud_intensity as f32;
		if let Some((kind, strength)) = covering {
			self.note_stage(kind);
			apply_stage(kind, strength, &mut temperature, &mut wind, &mut cloud, &mut self.flags);
			self.flags.snow |= temperature < 0.0;
		}
		self.temperature.push((temperature, is_day));
		self.humidity.push((natural.humidity as f32, is_day));
		self.wind_direction.push((natural.wind_angle_degrees as f32, is_day));
		self.wind_power.push((wind, is_day));
		self.cloudiness.push((cloud, is_day));
	}

	fn note_stage(
		&mut self,
		kind: StageKind,
	) {
		if !self.stage_ids.contains(&kind.id()) {
			self.stage_ids.push(kind.id());
		}
	}

	fn finish(
		self,
		fog: FogDay,
		air_front: f32,
		_tomorrow: &SeasonDay,
		overlap: bool,
	) -> DayForecast {
		let (start_hour, period) = match self.starts {
			Some((hour, period)) => (hour as f32, Some(period)),
			None => (0.0, None),
		};
		DayForecast {
			offset: self.offset,
			date: self.date,
			temperature: ForecastValue::of_hours(&self.temperature),
			humidity: ForecastValue::of_hours(&self.humidity),
			wind_direction: ForecastValue::of_hours(&self.wind_direction),
			wind_power: ForecastValue::of_hours(&self.wind_power),
			cloudiness: ForecastValue::of_hours(&self.cloudiness),
			fog,
			dawn: self.dawn as f32,
			dusk: self.dusk as f32,
			warm_air_front: air_front >= 0.0,
			air_front,
			weather_starts: period.is_some(),
			period,
			weather_start_hour: start_hour,
			weather_end_hour: self.ended_at.map_or(HOURS_PER_DAY as f32, |hour| hour as f32),
			weather_overlap: overlap,
			stage_ids: self.stage_ids,
			has_snow: self.flags.snow,
			has_heavy_rain: self.flags.heavy_rain,
			has_storm: self.flags.storm,
			has_tropical: self.flags.tropical,
			has_blizzard: self.flags.blizzard,
		}
	}
}

/// WP14: what a stage does to the forecast's hour.
fn apply_stage(
	kind: StageKind,
	strength: f32,
	temperature: &mut f32,
	wind: &mut f32,
	cloud: &mut f32,
	flags: &mut Flags,
) {
	match kind {
		StageKind::HeavyPrecip | StageKind::Storm | StageKind::IntroStorm => {
			*wind = if kind == StageKind::HeavyPrecip {
				0.5 * strength
			} else {
				0.2 + 0.5 * strength
			};
			*temperature -= WIND_COLD_DEGREES_PER_POWER * *wind;
			*cloud = 0.5 + 0.5 * *wind;
			flags.heavy_rain |= kind == StageKind::HeavyPrecip;
			flags.storm |= kind != StageKind::HeavyPrecip;
		}
		StageKind::Blizzard => {
			*wind = 0.75 + 0.25 * strength;
			flags.snow = true;
			flags.blizzard = true;
		}
		StageKind::TropicalStorm => {
			*wind = 0.4 + 0.6 * strength;
			flags.tropical = true;
		}
		_ => {
			*temperature += MILD_STAGE_TEMPERATURE_CHANGE;
			*cloud = MILD_STAGE_CLOUD_BASE + 0.5 * strength;
			flags.heavy_rain |= kind == StageKind::Showers;
		}
	}
}
