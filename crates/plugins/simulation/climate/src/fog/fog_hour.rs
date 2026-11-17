//! The fog of an hour on a fog day (spec weather WP15): a cosine hump over the span from two hours before dawn to the end of the fog, and a
//! second cosine on top of it.

use std::f64::consts::PI;

use crate::logic::hump::{cosine_blend, hump_between_hours};

use super::fog_day::FogDay;

/// The fog starts rising this many hours before dawn.
const HOURS_BEFORE_DAWN: f64 = 2.0;
/// The hump is scaled by the duration over this many hours before the second cosine (WP15).
const DURATION_SCALE_HOURS: f64 = 3.0;
const QUALITY_TWO_BASE: f64 = 0.5;
const QUALITY_TWO_SHARE: f64 = 0.5;
const NORMAL_BASE: f64 = 0.2;
const NORMAL_SHARE: f64 = 0.8;

/// How a fog day shows at one clock hour: the share `z` the day has reached (0 outside the fog's hours) and the channel value.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FogHour {
	/// 0 to 1: how far the fog has come (the same share lowers the cloud and moves the desaturation).
	pub reach: f64,
	/// The natural fog channel.
	pub fog: f64,
}

/// The strongest fog of a day: 0.2 to 1 by the day's strength, 0.5 to 1 at the highest fog quality.
pub fn fog_ceiling(
	strength: f32,
	fog_quality: u8,
) -> f64 {
	let strength = f64::from(strength);
	if fog_quality == 2 {
		QUALITY_TWO_BASE + QUALITY_TWO_SHARE * strength
	} else {
		NORMAL_BASE + NORMAL_SHARE * strength
	}
}

/// The fog at the clock hour `hour` of a day with `dawn_hour`.
pub fn fog_hour(
	day: &FogDay,
	hour: f64,
	dawn_hour: f64,
	fog_quality: u8,
) -> FogHour {
	let ceiling = fog_ceiling(day.strength, fog_quality);
	let duration = f64::from(day.duration_hours);
	if !day.has_fog || hour <= dawn_hour - HOURS_BEFORE_DAWN || hour >= dawn_hour + duration {
		return FogHour::default();
	}
	let hump = hump_between_hours(hour, dawn_hour - HOURS_BEFORE_DAWN, dawn_hour + duration);
	let reach = (hump * duration / DURATION_SCALE_HOURS).clamp(0.0, 1.0);
	FogHour {
		reach,
		fog: cosine_blend(reach, 0.0, ceiling),
	}
}

/// The cosine weight of a share, 0 to 1 (the blend the fog's desaturation and light use).
pub fn cosine_weight(share: f64) -> f64 {
	(1.0 - (share * PI).cos()) / 2.0
}
