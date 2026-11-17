//! The global light colour (spec weather WP18, D: 780 of 780 daytime hours of the stock's year within 1.5e-3): the season tables the game's own
//! script fills in, blended by the season, the cloud tint, the hour, the fog and the night.

use super::season_span::{SeasonSpan, season_span};
use crate::types::rgba::Rgba;
use crate::types::season_colour_key::DayPart;

/// The sky kinds of the colour tables.
const WARM: i32 = 0;
const NORMAL: i32 = 1;
const CLOUDY: i32 = 2;
/// The cloud tint: how far the air-mass temperature (plus this offset, times the scale) moves it, and its share of the colour.
const TINT_TEMPERATURE_OFFSET: f32 = 0.8;
const TINT_TEMPERATURE_SCALE: f32 = 0.625;
const TINT_SHARE: f32 = 0.8;
const HOURS_PER_DAY: f32 = 24.0;
/// The day colour holds until this many hours after high noon, then turns to the dusk colour.
const HOURS_AFTER_NOON: f32 = 2.0;

/// What the colour is worked out from.
#[derive(Debug, Clone, Copy)]
pub struct LightColourInputs {
	pub hour: f32,
	pub dawn: f32,
	pub dusk: f32,
	pub high_noon: f32,
	pub season_id: u8,
	pub season_progress: f32,
	pub air_mass_temperature: f32,
	/// The natural wind intensity.
	pub wind: f32,
	pub night_strength: f32,
	pub moon_float: f32,
	/// The fog intensity (final).
	pub fog: f32,
}

/// The colours the script sets for fog and night, for one side (outside or inside).
#[derive(Debug, Clone, Copy)]
pub struct FixedColours {
	pub fog: Rgba,
	pub night_without_moon: Rgba,
	pub night_with_moon: Rgba,
}

/// A table of the seasonal colours of one side: the part of the day, the sky kind and the season number.
pub trait SeasonColours {
	fn colour(
		&self,
		part: DayPart,
		sky: i32,
		season: i32,
	) -> Rgba;
}

fn blend(
	from: Rgba,
	to: Rgba,
	share: f32,
) -> Rgba {
	from.blend(to, share)
}

/// WP18 step 3: how cloudy the light is, 0 to 1, from the air-mass temperature and the wind.
fn cloud_tint(
	air_mass_temperature: f32,
	wind: f32,
) -> f32 {
	let cold = 1.0
		- ((air_mass_temperature + TINT_TEMPERATURE_OFFSET) * TINT_TEMPERATURE_SCALE)
			.clamp(0.0, 1.0);
	(cold * TINT_SHARE + wind).clamp(0.0, 1.0)
}

/// The colour of a kind of sky at a part of the day, blended along the season span.
fn kind_colour(
	table: &dyn SeasonColours,
	part: DayPart,
	sky: i32,
	span: SeasonSpan,
) -> Rgba {
	blend(table.colour(part, sky, span.from), table.colour(part, sky, span.to), span.blend)
}

/// WP18 step 4: dawn and day blend warm to cloudy; dusk goes through the normal colour in the middle.
fn segment_colour(
	table: &dyn SeasonColours,
	part: DayPart,
	tint: f32,
	span: SeasonSpan,
) -> Rgba {
	let warm = kind_colour(table, part, WARM, span);
	let cloudy = kind_colour(table, part, CLOUDY, span);
	if part != DayPart::Dusk {
		return blend(warm, cloudy, tint);
	}
	let normal = kind_colour(table, part, NORMAL, span);
	if tint < 0.5 {
		blend(warm, normal, tint * 2.0)
	} else {
		blend(cloudy, normal, 1.0 - (tint - 0.5) * 2.0)
	}
}

/// WP18 step 5: the colour at the clock hour from the three segments: dusk to dawn through the night, dawn to day, day to dusk.
fn colour_by_hour(
	inputs: &LightColourInputs,
	dawn: Rgba,
	day: Rgba,
	dusk: Rgba,
) -> Rgba {
	let (hour, dawn_hour, dusk_hour) = (inputs.hour, inputs.dawn, inputs.dusk);
	let afternoon = inputs.high_noon + HOURS_AFTER_NOON;
	if hour < dawn_hour || hour > dusk_hour {
		let night_hours = HOURS_PER_DAY - dusk_hour + dawn_hour;
		let into_night = if hour > dusk_hour {
			(hour - dusk_hour) / night_hours
		} else {
			(HOURS_PER_DAY - dusk_hour + hour) / night_hours
		};
		blend(dusk, dawn, into_night)
	} else if hour < afternoon {
		blend(dawn, day, (hour - dawn_hour) / (afternoon - dawn_hour))
	} else {
		blend(day, dusk, (hour - afternoon) / (dusk_hour - afternoon))
	}
}

/// The global light colour of one side at the moment `inputs` describe; `fog_colour` is the fog colour this client or server uses
/// (WP18 step 6).
pub fn global_light_colour(
	table: &dyn SeasonColours,
	fixed: &FixedColours,
	inputs: &LightColourInputs,
) -> Rgba {
	let tint = cloud_tint(inputs.air_mass_temperature, inputs.wind);
	let span = season_span(inputs.season_id, inputs.season_progress);
	let dawn = segment_colour(table, DayPart::Dawn, tint, span);
	let day = segment_colour(table, DayPart::Day, tint, span);
	let dusk = segment_colour(table, DayPart::Dusk, tint, span);
	let mut colour = colour_by_hour(inputs, dawn, day, dusk);
	if inputs.fog > 0.0 {
		colour = blend(colour, fixed.fog, inputs.fog);
	}
	let night = blend(fixed.night_without_moon, fixed.night_with_moon, inputs.moon_float);
	blend(colour, night, inputs.night_strength)
}
