//! The strength of a front (spec weather WP2): from the air mass at noon of the last four days, those that still had the old sign.

use crate::logic::day_calendar::{ClockMoment, DayCalendar};
use crate::logic::simplex_noise::simplex_noise;

use super::front_type::FrontType;

/// A front weaker than this starts no period (WP2, `FRONT_STRENGTH_THRESHOLD`).
pub const FRONT_STRENGTH_THRESHOLD: f32 = 0.1;
/// The days looked at: the day of the tick and the three before it.
const DAYS_LOOKED_AT: i32 = 4;
const MINUTES_PER_HOUR: f64 = 60.0;
/// The air mass of a day is read at its noon.
const NOON_HOURS: f64 = 12.0;
/// The share of the strength that comes from the recent strong days, and the share from the strongest of all.
const RECENT_SHARE: f32 = 0.75;
const STRONGEST_SHARE: f32 = 0.25;

/// What the strength of a front is worked out from.
#[derive(Debug, Clone, Copy)]
pub struct FrontClockReading {
	/// The world's air-mass noise offset (A).
	pub offset_a: f64,
	/// The hours per unit of air-mass noise of the `Rain` option.
	pub noise_period_hours: f64,
	/// The world age at the tick.
	pub age_hours: f64,
	/// The date and the whole minute of the tick on the game's clock.
	pub moment: ClockMoment,
	/// How the hours back to each midnight are counted (the host's zone, as the stock does).
	pub calendar: DayCalendar,
}

/// The air mass at noon of the day `days_back` days before the tick, as a 32-bit number.
fn midday_air_mass(
	now: &FrontClockReading,
	days_back: i32,
) -> f32 {
	let midnight_age = now.age_hours
		- now.calendar.minutes_since_midnight(now.moment, days_back) / MINUTES_PER_HOUR;
	simplex_noise(now.offset_a, (midnight_age.floor() + NOON_HOURS) / now.noise_period_hours) as f32
}

/// WP2: the strength of the front that ends now, `front` being the type it had (the sign the air mass had before it turned).
pub fn front_strength(
	front: FrontType,
	now: &FrontClockReading,
) -> f32 {
	let mut two_days_cache = [-1.0_f32; 2];
	let mut strongest = 0.0_f32;
	let mut strength = 0.0_f32;
	for days_back in (0..DAYS_LOOKED_AT).rev() {
		let air_mass = midday_air_mass(now, days_back);
		if FrontType::of_air_mass(air_mass) != front {
			continue;
		}
		let size = air_mass.abs();
		strongest = strongest.max(size);
		let recent = two_days_cache.iter().fold(size, |most, &cached| most.max(cached));
		two_days_cache = [size, two_days_cache[0]];
		strength = recent * RECENT_SHARE + strongest * STRONGEST_SHARE;
	}
	strength
}
