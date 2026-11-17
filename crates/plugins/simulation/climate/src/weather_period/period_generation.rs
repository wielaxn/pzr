//! Laying out a period when a front passes (spec weather WP1 to WP3): the real generator and the forecast's dummy both come through here.

use crate::logic::day_calendar::{ClockMoment, DayCalendar};
use crate::logic::natural_climate::air_mass_period;
use crate::logic::noise_offsets::NoiseOffsets;

use super::front_strength::{FRONT_STRENGTH_THRESHOLD, FrontClockReading, front_strength};
use super::front_type::FrontType;
use super::period_plan::plan_period;
use super::period_request::{FrontDate, PeriodRequest};
use super::running_period::WeatherPeriod;

/// What a front's period depends on besides the date: the world's offsets and options.
#[derive(Debug, Clone, Copy)]
pub struct WorldWeather {
	pub offsets: NoiseOffsets,
	pub rain_option: u8,
	pub calendar: DayCalendar,
}

/// The season values of the day a front passes on.
#[derive(Debug, Clone, Copy)]
pub struct DaySeason {
	pub id: u8,
	pub mean_temperature: f32,
}

/// A tick at which an air mass has turned.
#[derive(Debug, Clone, Copy)]
pub struct FrontTick {
	pub age_hours: f64,
	pub moment: ClockMoment,
	/// The front wind of the tick before (WP4).
	pub wind_angle_degrees: f32,
}

/// WP2 and WP5: the period a front of type `old_front` makes at this tick, or `None` when the front is too weak.
pub fn period_for_front(
	old_front: FrontType,
	world: &WorldWeather,
	tick: &FrontTick,
	season: &DaySeason,
) -> Option<WeatherPeriod> {
	let reading = FrontClockReading {
		offset_a: world.offsets.a,
		noise_period_hours: air_mass_period(world.rain_option),
		age_hours: tick.age_hours,
		moment: tick.moment,
		calendar: world.calendar,
	};
	let strength = front_strength(old_front, &reading);
	if strength < FRONT_STRENGTH_THRESHOLD {
		return None;
	}
	let request = PeriodRequest {
		front: old_front,
		front_strength: strength,
		start_age_hours: tick.age_hours,
		date: FrontDate {
			year: tick.moment.year,
			month: tick.moment.month,
			day: tick.moment.day,
		},
		offsets: world.offsets,
		season_id: season.id,
		day_mean_temperature: season.mean_temperature,
		rain_option: world.rain_option,
	};
	Some(WeatherPeriod::laid_out(
		plan_period(&request),
		old_front,
		strength,
		tick.wind_angle_degrees,
	))
}
