//! The climate numbers of a clear day at an hour, for a run that fixes the hour of the day (`spec/render/lighting-sky.md` LS11, LS12).
//!
//! The climate manager that holds these numbers in play does not exist yet; until it does, a picture whose hour is fixed (the setting that
//! tests use) reads them from here. They are the measured shape of the default start date (9 July 1993) in clear weather:
//! the night strength by the cosine hump of `spec/sim/calendar-climate.md` C4.3, the ambient and the daylight strength as the day's level
//! times its complement, and the colour and its alpha by the table of LS11 read between its rows. Other dates, seasons and weather move the
//! numbers (the colour table by month is open); this is not the climate, it is a stand-in with the right look.

use super::climate_light::{ClimateLight, ExteriorColour};

/// Hours in a day.
const HOURS_PER_DAY: f32 = 24.0;
/// The start date's dusk and dawn hours (`spec/sim/calendar-climate.md` C3, measured: dawn 7.05, dusk 21.58).
const DUSK_HOUR: f32 = 21.58;
const DAWN_HOUR: f32 = 7.05;
/// The ambient and the daylight strength of a clear day: 0.852 to 0.857 at every hour from 07:00 to 21:00 (LS11).
const CLEAR_DAY_LEVEL: f32 = 0.855;
/// The desaturation of July (LS-N2: 0.04, here the measured 0.038).
const JULY_DESATURATION: f32 = 0.038;
/// The moon float of the start date (Li10: 0.75).
const START_DATE_MOON: f32 = 0.75;
/// C4.3: the night strength is twice the hump, held at 1.
const NIGHT_PER_HUMP: f32 = 2.0;

/// One row of the table of LS11: the exterior colour at an hour.
struct ColourRow {
	hour: f32,
	red: f32,
	green: f32,
	blue: f32,
	alpha: f32,
}

const fn row(
	hour: f32,
	red: f32,
	green: f32,
	blue: f32,
	alpha: f32,
) -> ColourRow {
	ColourRow {
		hour,
		red,
		green,
		blue,
		alpha,
	}
}

/// The rows of LS11 (run `lg-probe1`, 17 hours): the night grey 0.31 with alpha 0.8 from 00:00 to 04:00 and again at midnight, dawn, the day
/// at 07:00, 12:00, 16:00 and 21:00, dusk. The noon and 16:00 alphas are read from the table's "0.72 to 0.79".
const COLOUR_ROWS: [ColourRow; 13] = [
	row(0.0, 0.310, 0.310, 0.310, 0.800),
	row(4.0, 0.310, 0.310, 0.310, 0.800),
	row(5.02, 0.352, 0.369, 0.381, 0.786),
	row(5.52, 0.411, 0.455, 0.486, 0.762),
	row(6.02, 0.458, 0.526, 0.572, 0.741),
	row(6.52, 0.487, 0.574, 0.633, 0.724),
	row(7.02, 0.495, 0.591, 0.656, 0.720),
	row(12.0, 0.604, 0.637, 0.647, 0.755),
	row(16.0, 0.691, 0.672, 0.639, 0.760),
	row(21.02, 0.587, 0.603, 0.616, 0.790),
	row(22.02, 0.559, 0.584, 0.606, 0.790),
	row(23.02, 0.457, 0.478, 0.494, 0.789),
	row(24.0, 0.310, 0.310, 0.310, 0.800),
];

/// C4.3: the night strength of an hour: twice the cosine hump that rises from 0 at dusk to 1 half way to dawn and falls back to 0 at dawn.
fn night_strength_at(hour: f32) -> f32 {
	let span = DAWN_HOUR + HOURS_PER_DAY - DUSK_HOUR;
	let since_dusk = (hour - DUSK_HOUR).rem_euclid(HOURS_PER_DAY);
	if since_dusk >= span {
		return 0.0;
	}
	let half = span / 2.0;
	let progress = if since_dusk <= half {
		since_dusk / half
	} else {
		(span - since_dusk) / half
	};
	let hump = (1.0 - (std::f32::consts::PI * progress).cos()) / 2.0;
	(NIGHT_PER_HUMP * hump).min(1.0)
}

/// The exterior colour at an hour, read linearly between the rows of the table.
fn exterior_colour_at(hour: f32) -> ExteriorColour {
	let upper =
		COLOUR_ROWS.iter().position(|row| row.hour >= hour).unwrap_or(COLOUR_ROWS.len() - 1);
	let upper_row = &COLOUR_ROWS[upper];
	let lower_row = &COLOUR_ROWS[upper.saturating_sub(1)];
	let span = upper_row.hour - lower_row.hour;
	let share = if span <= 0.0 {
		1.0
	} else {
		((hour - lower_row.hour) / span).clamp(0.0, 1.0)
	};
	let between = |from: f32, to: f32| from + (to - from) * share;
	ExteriorColour {
		red: between(lower_row.red, upper_row.red),
		green: between(lower_row.green, upper_row.green),
		blue: between(lower_row.blue, upper_row.blue),
		alpha: between(lower_row.alpha, upper_row.alpha),
	}
}

impl ClimateLight {
	/// The numbers of a clear day on the start date at `hour` (0 to 24, taken modulo a day).
	// pzr:dev D153 the climate numbers of a picture are those of a clear day on the start date at the hour asked for, where the stock reads its climate manager
	pub fn at_hour(hour: f32) -> ClimateLight {
		let hour = hour.rem_euclid(HOURS_PER_DAY);
		let night_strength = night_strength_at(hour);
		let day = (1.0 - night_strength) * CLEAR_DAY_LEVEL;
		ClimateLight {
			ambient: day,
			night_strength,
			daylight_strength: day,
			desaturation: JULY_DESATURATION,
			moon: START_DATE_MOON,
			exterior: exterior_colour_at(hour),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::sky_light::sky_light;
	use crate::logic::{Light, SkySettings};

	fn sky_at(hour: f32) -> Light {
		sky_light(&ClimateLight::at_hour(hour), &SkySettings::default())
	}

	#[test]
	fn ls11_the_dark_of_night_is_the_games_47() {
		for hour in [0.0, 1.0, 2.5, 4.0] {
			assert_eq!(sky_at(hour), Light::grey(47), "hour {hour}");
		}
	}

	#[test]
	fn ls11_the_day_is_full_light() {
		for hour in [7.5, 9.0, 12.0, 16.0, 20.0, 21.0] {
			assert_eq!(sky_at(hour), Light::FULL, "hour {hour}");
		}
	}

	#[test]
	fn ls11_the_numbers_of_the_tabled_hours_are_close() {
		// (hour, night strength, ambient) of the table; the formula follows within a couple of hundredths.
		for (hour, night, ambient) in [
			(5.02, 0.791, 0.178),
			(5.52, 0.484, 0.440),
			(6.02, 0.233, 0.654),
			(6.52, 0.062, 0.800),
			(22.02, 0.039, 0.821),
			(23.02, 0.413, 0.502),
		] {
			let climate = ClimateLight::at_hour(hour);
			assert!(
				(climate.night_strength - night).abs() < 0.03,
				"night strength at {hour}: {}",
				climate.night_strength
			);
			assert!(
				(climate.ambient - ambient).abs() < 0.04,
				"ambient at {hour}: {}",
				climate.ambient
			);
		}
	}

	#[test]
	fn dusk_and_dawn_are_between_night_and_day() {
		let dawn = sky_at(5.52);
		assert!(dawn.red > 47 && dawn.red < 255, "{dawn:?}");
		assert!(sky_at(23.02).red > 47);
		assert!(sky_at(23.5).red < sky_at(23.02).red, "darker later in the evening");
	}

	#[test]
	fn the_hour_wraps_round_the_day() {
		assert_eq!(sky_at(24.0), sky_at(0.0));
		assert_eq!(sky_at(36.0), sky_at(12.0));
		assert_eq!(sky_at(-1.0), sky_at(23.0));
	}
}
