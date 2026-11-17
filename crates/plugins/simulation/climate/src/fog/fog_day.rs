//! The roll of a day's fog (spec weather WP15): drawn once per date from the generator seeded by the date and offsets `C` and `D`.

use crate::logic::noise_offsets::NoiseOffsets;
use crate::weather_period::period_request::FrontDate;
use crate::weather_period::period_seed::generator_for_date;

/// A day has fog when the roll (0 to 999) is below this.
const FOG_ROLL_BELOW: i32 = 200;
/// A roll below this gives full strength and two more hours of fog.
const FULL_FOG_ROLL_BELOW: i32 = 25;
const ROLL_RANGE: i32 = 1000;
const BASE_DURATION_HOURS: f32 = 4.0;
const FULL_FOG_EXTRA_HOURS: f32 = 2.0;
const HOURS_PER_DAY: f32 = 24.0;
/// The air-mass reading that sets the day's cold, in degrees per unit.
const AIR_MASS_DEGREES: f32 = 8.0;
/// The mean-temperature bands of the duration: (below this mean, hours per unit of strength, hours per unit of the second draw).
const DURATION_BANDS: [(f32, f32, f32); 3] = [(0.0, 5.0, 8.0), (10.0, 2.5, 5.0), (20.0, 1.5, 2.5)];
const WARM_DURATION_PER_STRENGTH: f32 = 1.0;
const WARM_DURATION_PER_DRAW: f32 = 1.0;

/// A day's fog: whether it has any, how strong it is (before the client's quality rescale) and how many hours it lasts after dawn.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FogDay {
	pub has_fog: bool,
	pub strength: f32,
	pub duration_hours: f32,
}

/// WP15: the fog of a date. `air_mass_reading` is the air-mass noise 36 hours before the date was first polled (the day's cold);
/// `dawn_hour` is the date's dawn.
pub fn fog_of_day(
	date: FrontDate,
	offsets: NoiseOffsets,
	day_mean_temperature: f32,
	dawn_hour: f32,
	air_mass_reading: f32,
) -> FogDay {
	let mut random = generator_for_date(date, offsets.c, offsets.d);
	let roll = random.next_int(ROLL_RANGE);
	if roll >= FOG_ROLL_BELOW {
		return FogDay::default();
	}
	let mut duration = BASE_DURATION_HOURS;
	let strength = if roll < FULL_FOG_ROLL_BELOW {
		duration += FULL_FOG_EXTRA_HOURS;
		1.0
	} else {
		random.next_float()
	};
	let draw = random.next_float();
	let mean = day_mean_temperature + air_mass_reading * AIR_MASS_DEGREES;
	let (per_strength, per_draw) =
		DURATION_BANDS.iter().find(|(below, _, _)| mean < *below).map_or(
			(WARM_DURATION_PER_STRENGTH, WARM_DURATION_PER_DRAW),
			|&(_, strength, draw)| (strength, draw),
		);
	duration += per_strength * strength;
	duration += per_draw * draw;
	if duration > HOURS_PER_DAY - dawn_hour {
		duration = HOURS_PER_DAY - dawn_hour - 1.0;
	}
	FogDay {
		has_fog: true,
		strength,
		duration_hours: duration,
	}
}
