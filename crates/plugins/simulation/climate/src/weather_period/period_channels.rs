//! What a running period writes on the climate channels each tick (spec weather WP10): for each channel a target and how far the channel
//! goes towards it; the final value is the natural one plus that share of the way to the target.

use super::cloud_tint::CloudTint;
use super::front_type::FrontType;
use super::running_period::WeatherPeriod;
use super::stage_kind::StageKind;

/// The coldest a period makes the air, in degrees below the natural temperature.
pub const MAX_TEMPERATURE_INFLUENCE: f32 = 7.0;
const CLOUD_FLOOR: f32 = 0.5;
const CLOUD_FLOOR_NIGHT_SHARE: f32 = 0.5;
const BLIZZARD_CLOUD_CLEARING: f32 = 0.75;
const LIGHT_INTENSITY_TARGET: f32 = 0.4;
const DESATURATION_TARGET: f32 = 0.3;
const AMBIENT_RAIN_DIMMING: f32 = 0.55;
const TROPICAL_AMBIENT_EXTRA: f32 = 0.35;
const WIND_ANGLE_PUSH: f32 = 0.7;
/// The wind and fog overrides ramp up over the first third of a stage.
const RAMP_UP_FACTOR: f32 = 3.0;
const ANGLE_SIGN_FROM_DEGREES: f32 = 90.0;
const ANGLE_SIGN_TO_DEGREES: f32 = 270.0;

/// A target and how far the channel goes towards it, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Override {
	pub value: f32,
	pub share: f32,
}

/// The new-fog tint a stage asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FogTint {
	Storm,
	Tropical,
}

/// The channels a period overrides at a tick; `None` leaves a channel natural.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PeriodOverrides {
	pub precipitation: Option<Override>,
	pub cloud: Option<Override>,
	pub global_light_colour: Option<(CloudTint, f32)>,
	pub global_light_intensity: Option<Override>,
	pub desaturation: Option<Override>,
	pub temperature: Option<Override>,
	/// Ambient and daylight strength share one override.
	pub light_strength: Option<Override>,
	pub wind_intensity: Option<Override>,
	pub wind_angle_intensity: Option<Override>,
	pub fog: Option<Override>,
	pub fog_tint: Option<(FogTint, f32)>,
}

/// The natural values a period's overrides are made against.
#[derive(Debug, Clone, Copy)]
pub struct NaturalValues {
	pub night_strength: f32,
	pub cloud_intensity: f32,
	pub temperature: f32,
}

/// The client option `fogQuality` changes the stage fog and the tropical dimming at quality 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FogQuality(pub u8);

impl FogQuality {
	fn is_highest(self) -> bool {
		self.0 == 2
	}
}

/// WP10: the overrides of a running period at a world age; none when no stage runs.
pub fn period_overrides(
	period: &WeatherPeriod,
	age_hours: f64,
	natural: &NaturalValues,
	fog_quality: FogQuality,
) -> PeriodOverrides {
	let Some(stage) = period.current_stage() else {
		return PeriodOverrides::default();
	};
	let (progress, folded) = period.stage_progress(age_hours);
	let moment = StageMoment {
		kind: stage.kind,
		stage_fog: stage.fog_strength,
		strength: period.current_strength(),
		precipitation: period.precipitation(),
		noise: period.weather_noise(),
		progress: progress as f32,
		folded: folded as f32,
		ramp: (RAMP_UP_FACTOR * folded as f32).min(1.0),
		angle_sign: wind_angle_sign(period.wind_angle_degrees()),
		front: period.front(),
		tint: period.tint(),
	};
	let mut overrides = PeriodOverrides {
		precipitation: Some(Override {
			value: moment.precipitation,
			share: 1.0,
		}),
		cloud: Some(cloud(&moment, natural)),
		global_light_colour: Some((
			moment.tint,
			moment.precipitation * (1.0 - natural.night_strength),
		)),
		global_light_intensity: Some(Override {
			value: LIGHT_INTENSITY_TARGET,
			share: moment.precipitation * (1.0 - natural.night_strength),
		}),
		desaturation: Some(Override {
			value: DESATURATION_TARGET,
			share: moment.strength,
		}),
		temperature: Some(temperature(&moment, natural)),
		light_strength: Some(light_strength(&moment, natural, fog_quality)),
		..PeriodOverrides::default()
	};
	set_wind(&mut overrides, &moment);
	set_fog(&mut overrides, &moment, fog_quality);
	overrides
}

/// The stage's state the rules below read.
struct StageMoment {
	kind: StageKind,
	stage_fog: f32,
	strength: f32,
	precipitation: f32,
	noise: f32,
	progress: f32,
	folded: f32,
	ramp: f32,
	angle_sign: f32,
	front: FrontType,
	tint: CloudTint,
}

/// +1 when the period's wind angle is in the half turn from 90 to 270 degrees, else -1.
fn wind_angle_sign(angle_degrees: f32) -> f32 {
	if (ANGLE_SIGN_FROM_DEGREES..ANGLE_SIGN_TO_DEGREES).contains(&angle_degrees) {
		1.0
	} else {
		-1.0
	}
}

fn cloud(
	moment: &StageMoment,
	natural: &NaturalValues,
) -> Override {
	let overcast = CLOUD_FLOOR + CLOUD_FLOOR_NIGHT_SHARE * (1.0 - natural.night_strength);
	let mut value = overcast.max(natural.cloud_intensity);
	if moment.kind == StageKind::Blizzard {
		value *= 1.0 - BLIZZARD_CLOUD_CLEARING * moment.folded;
	}
	Override {
		value,
		share: moment.strength,
	}
}

/// A warm-to-cold front cools the air, a cold-to-warm one warms it, by up to 7 degrees at half strength.
fn temperature(
	moment: &StageMoment,
	natural: &NaturalValues,
) -> Override {
	let change = MAX_TEMPERATURE_INFLUENCE * (2.0 * moment.strength).min(1.0);
	let value = match moment.front {
		FrontType::ColdToWarm => natural.temperature + change,
		_ => natural.temperature - change,
	};
	Override {
		value,
		share: moment.strength,
	}
}

fn light_strength(
	moment: &StageMoment,
	natural: &NaturalValues,
	fog_quality: FogQuality,
) -> Override {
	let mut dimming = AMBIENT_RAIN_DIMMING;
	if moment.kind == StageKind::TropicalStorm && !fog_quality.is_highest() {
		dimming += TROPICAL_AMBIENT_EXTRA * moment.folded;
	}
	let value = (1.0 - dimming * moment.precipitation).min(1.0 - natural.night_strength);
	Override {
		value,
		share: moment.precipitation,
	}
}

/// The wind and its angle in the stages that bring their own wind.
fn set_wind(
	overrides: &mut PeriodOverrides,
	moment: &StageMoment,
) {
	let noise = moment.noise;
	let intensity = match moment.kind {
		StageKind::Showers => Some(0.1 * noise),
		StageKind::HeavyPrecip => Some(0.5 * noise),
		StageKind::Storm | StageKind::IntroStorm => Some(0.2 + 0.5 * noise),
		StageKind::Blizzard => Some(0.75 + 0.25 * noise),
		StageKind::TropicalStorm => Some(0.4 + 0.6 * noise),
		_ => None,
	};
	overrides.wind_intensity = intensity.map(|value| Override {
		value,
		share: moment.ramp,
	});
	let angle = match moment.kind {
		StageKind::Showers => Some(0.0),
		StageKind::HeavyPrecip
		| StageKind::Storm
		| StageKind::IntroStorm
		| StageKind::Blizzard
		| StageKind::TropicalStorm => Some(WIND_ANGLE_PUSH * noise * moment.angle_sign),
		_ => None,
	};
	overrides.wind_angle_intensity = angle.map(|value| Override {
		value,
		share: moment.ramp,
	});
}

/// A period suppresses the natural fog, except in storms, blizzards and tropical storms, which bring their own.
fn set_fog(
	overrides: &mut PeriodOverrides,
	moment: &StageMoment,
	fog_quality: FogQuality,
) {
	let quiet = |share: f32| {
		Some(Override {
			value: 0.0,
			share,
		})
	};
	let own_fog = |share: f32| {
		Some(Override {
			value: moment.stage_fog,
			share,
		})
	};
	overrides.fog = match moment.kind {
		StageKind::Start => quiet(moment.progress),
		StageKind::Clearing => quiet(1.0 - moment.progress),
		StageKind::Storm | StageKind::IntroStorm if fog_quality.is_highest() => None,
		StageKind::Storm | StageKind::IntroStorm if moment.stage_fog > 0.0 => own_fog(moment.ramp),
		StageKind::Storm | StageKind::IntroStorm => quiet(1.0),
		StageKind::Blizzard | StageKind::TropicalStorm if fog_quality.is_highest() => None,
		StageKind::Blizzard | StageKind::TropicalStorm => own_fog(moment.ramp),
		_ => quiet(1.0),
	};
	let tint = match moment.kind {
		StageKind::Storm | StageKind::IntroStorm => Some(FogTint::Storm),
		StageKind::TropicalStorm => Some(FogTint::Tropical),
		_ => None,
	};
	if moment.stage_fog > 0.0 && !fog_quality.is_highest() {
		overrides.fog_tint = tint.map(|tint| (tint, moment.ramp));
	}
}
