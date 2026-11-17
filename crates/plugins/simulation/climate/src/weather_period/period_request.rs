//! What a period is laid out from (spec weather WP5, WP6 and WP-R).

use crate::logic::noise_offsets::NoiseOffsets;

use super::front_type::FrontType;

/// The date a front passes on: the year, the month counted from 0 and the day counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrontDate {
	pub year: i32,
	pub month: i32,
	pub day: i32,
}

/// The inputs of the stage list: the stock's lists are a function of exactly these.
#[derive(Debug, Clone, Copy)]
pub struct PeriodRequest {
	pub front: FrontType,
	pub front_strength: f32,
	/// The world age the first stage begins at.
	pub start_age_hours: f64,
	pub date: FrontDate,
	pub offsets: NoiseOffsets,
	/// The season id of the manager's season object (1 spring, 2 summer, 3, 4 autumn, 5 winter).
	pub season_id: u8,
	/// The day's mean temperature in degrees.
	pub day_mean_temperature: f32,
	/// The sandbox `Rain` option, 1 to 5.
	pub rain_option: u8,
}
