//! Starting and stopping weather by hand (spec weather WP12): the scripts' and the admin's calls.

use super::ClimateManager;
use crate::logic::day_season::day_season;
use crate::types::clock_reading::ClockReading;
use crate::weather_period::front_strength::FRONT_STRENGTH_THRESHOLD;
use crate::weather_period::front_type::FrontType;
use crate::weather_period::period_plan::{plan_custom_period, plan_period};
use crate::weather_period::period_request::{FrontDate, PeriodRequest};
use crate::weather_period::running_period::WeatherPeriod;
use crate::weather_period::stage_kind::StageKind;
use crate::weather_period::weather_event::WeatherEventKind;

/// The front strength of a period made from a single stage or the winter-is-coming storm.
const FIXED_FRONT_STRENGTH: f32 = 0.95;
/// The length of the start-up and of the clearing around a single stage.
const FRAME_STAGE_HOURS: f32 = 1.0;

impl ClimateManager {
	/// `triggerCustomWeather(strength, warmFront)`: a period of the given front strength, unless one runs. Answers whether it was allowed
	/// (a front below the threshold makes no period).
	pub fn trigger_custom_weather(
		&mut self,
		reading: &ClockReading,
		strength: f32,
		warm_front: bool,
	) -> bool {
		if self.weather.is_running() {
			return false;
		}
		if strength < FRONT_STRENGTH_THRESHOLD {
			return true;
		}
		let front = if warm_front {
			FrontType::WarmToCold
		} else {
			FrontType::ColdToWarm
		};
		let season = day_season(reading.date, self.settings.temperature);
		let moment = Self::clock_moment(reading);
		let request = PeriodRequest {
			front,
			front_strength: strength,
			start_age_hours: reading.age_hours,
			date: FrontDate {
				year: moment.year,
				month: moment.month,
				day: moment.day,
			},
			offsets: self.offsets,
			season_id: season.id,
			day_mean_temperature: season.mean_temperature,
			rain_option: self.settings.rain,
		};
		let period = WeatherPeriod::laid_out(
			plan_period(&request),
			front,
			strength,
			self.front_wind_angle_degrees,
		);
		self.begin_period(period);
		true
	}

	/// `triggerCustomWeatherStage(stage, hours)`: the single-stage period start-up, the stage, clearing, at strength 0.95; refused while a
	/// period runs.
	pub fn trigger_custom_weather_stage(
		&mut self,
		reading: &ClockReading,
		stage: StageKind,
		hours: f32,
	) -> bool {
		if self.weather.is_running() {
			return false;
		}
		let plan = plan_custom_period(stage, hours, FRAME_STAGE_HOURS, reading.age_hours);
		let period = WeatherPeriod::laid_out(
			plan,
			FrontType::WarmToCold,
			FIXED_FRONT_STRENGTH,
			self.front_wind_angle_degrees,
		);
		self.begin_period(period);
		true
	}

	/// `triggerWinterIsComingStorm()`: a warm-to-cold period of strength 0.95.
	pub fn trigger_winter_is_coming_storm(
		&mut self,
		reading: &ClockReading,
	) -> bool {
		self.trigger_custom_weather(reading, FIXED_FRONT_STRENGTH, true)
	}

	/// Stops the running period (by hand): its overrides end and `OnWeatherPeriodStop` is queued. Thunder clouds are the caller's to stop.
	pub fn stop_weather(&mut self) {
		if self.weather.is_running() {
			self.weather.stop();
		}
		self.queue_event(WeatherEventKind::PeriodStop);
		self.clear_period_overrides();
		self.thunder.stop_all();
	}
}
