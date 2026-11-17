//! The global light intensity (spec weather WP18, S: no draw reads it; Lua does): from the day's light strength, by the hour.

use crate::fog::fog_hour::cosine_weight;

/// The share of the daylight the intensity has at dawn and dusk: on the server, and on a client with the weather shader.
const EDGE_SHARE_SERVER: f32 = 0.25;
const EDGE_SHARE_CLIENT: f32 = 0.8;
/// The intensity the night goes to at its deepest.
const NIGHT_INTENSITY: f32 = 0.4;
/// A fog hour moves the intensity toward this.
const FOG_INTENSITY: f32 = 0.8;
const HOURS_AFTER_NOON: f32 = 2.0;

/// What the intensity is worked out from.
#[derive(Debug, Clone, Copy)]
pub struct LightIntensityInputs {
	pub hour: f32,
	pub dawn: f32,
	pub dusk: f32,
	pub high_noon: f32,
	/// The day's light strength base: the natural daylight strength.
	pub daylight: f32,
	/// The natural night strength: how far the intensity has gone toward its night value.
	pub night_strength: f32,
	/// How far the day's fog has come (`z`, 0 to 1), 0 on no fog.
	pub fog_reach: f32,
	/// Whether the client has the weather shader.
	pub client_shader: bool,
}

fn lerp(
	share: f32,
	from: f32,
	to: f32,
) -> f32 {
	from + share * (to - from)
}

/// The natural global light intensity at the hour.
pub fn global_light_intensity(inputs: &LightIntensityInputs) -> f32 {
	let edge_share = if inputs.client_shader {
		EDGE_SHARE_CLIENT
	} else {
		EDGE_SHARE_SERVER
	};
	let base = inputs.daylight;
	let edge = edge_share * base;
	let (hour, dawn, dusk) = (inputs.hour, inputs.dawn, inputs.dusk);
	let afternoon = inputs.high_noon + HOURS_AFTER_NOON;
	let value = if hour < dawn || hour > dusk {
		lerp(inputs.night_strength, edge, NIGHT_INTENSITY)
	} else if hour < afternoon {
		lerp((hour - dawn) / (afternoon - dawn), edge, base)
	} else {
		lerp((hour - afternoon) / (dusk - afternoon), base, edge)
	};
	if inputs.fog_reach > 0.0 {
		return lerp(cosine_weight(f64::from(inputs.fog_reach)) as f32, value, FOG_INTENSITY);
	}
	value
}
