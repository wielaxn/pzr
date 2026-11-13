//! The thirteen float channels of the climate manager, in the manager's own order (spec calendar-climate, "Control and reading").

use crate::logic::tunables::{
	TEMPERATURE_RANGE, UNIT_RANGE, VIEW_DISTANCE_RANGE, WIND_ANGLE_INTENSITY_RANGE,
};

/// One float channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloatChannelId {
	Desaturation,
	GlobalLightIntensity,
	NightStrength,
	PrecipitationIntensity,
	Temperature,
	FogIntensity,
	WindIntensity,
	WindAngleIntensity,
	CloudIntensity,
	Ambient,
	ViewDistance,
	DaylightStrength,
	Humidity,
}

/// How many float channels there are.
pub const FLOAT_CHANNEL_COUNT: usize = 13;

impl FloatChannelId {
	pub const ALL: [FloatChannelId; FLOAT_CHANNEL_COUNT] = [
		FloatChannelId::Desaturation,
		FloatChannelId::GlobalLightIntensity,
		FloatChannelId::NightStrength,
		FloatChannelId::PrecipitationIntensity,
		FloatChannelId::Temperature,
		FloatChannelId::FogIntensity,
		FloatChannelId::WindIntensity,
		FloatChannelId::WindAngleIntensity,
		FloatChannelId::CloudIntensity,
		FloatChannelId::Ambient,
		FloatChannelId::ViewDistance,
		FloatChannelId::DaylightStrength,
		FloatChannelId::Humidity,
	];

	/// The channel's number (`ClimateManager.FLOAT_*`).
	pub fn index(self) -> usize {
		self as usize
	}

	pub fn from_index(index: usize) -> Option<FloatChannelId> {
		FloatChannelId::ALL.get(index).copied()
	}

	/// The channel's name as the scripts read it.
	pub fn name(self) -> &'static str {
		match self {
			FloatChannelId::Desaturation => "Desaturation",
			FloatChannelId::GlobalLightIntensity => "GlobalLightIntensity",
			FloatChannelId::NightStrength => "NightStrength",
			FloatChannelId::PrecipitationIntensity => "PrecipitationIntensity",
			FloatChannelId::Temperature => "Temperature",
			FloatChannelId::FogIntensity => "FogIntensity",
			FloatChannelId::WindIntensity => "WindIntensity",
			FloatChannelId::WindAngleIntensity => "WindAngleIntensity",
			FloatChannelId::CloudIntensity => "CloudIntensity",
			FloatChannelId::Ambient => "Ambient",
			FloatChannelId::ViewDistance => "ViewDistance",
			FloatChannelId::DaylightStrength => "DaylightStrength",
			FloatChannelId::Humidity => "Humidity",
		}
	}

	/// The channel's constant name in the scripts and in a scene file (`FLOAT_TEMPERATURE`).
	pub fn constant_name(self) -> &'static str {
		match self {
			FloatChannelId::Desaturation => "FLOAT_DESATURATION",
			FloatChannelId::GlobalLightIntensity => "FLOAT_GLOBAL_LIGHT_INTENSITY",
			FloatChannelId::NightStrength => "FLOAT_NIGHT_STRENGTH",
			FloatChannelId::PrecipitationIntensity => "FLOAT_PRECIPITATION_INTENSITY",
			FloatChannelId::Temperature => "FLOAT_TEMPERATURE",
			FloatChannelId::FogIntensity => "FLOAT_FOG_INTENSITY",
			FloatChannelId::WindIntensity => "FLOAT_WIND_INTENSITY",
			FloatChannelId::WindAngleIntensity => "FLOAT_WIND_ANGLE_INTENSITY",
			FloatChannelId::CloudIntensity => "FLOAT_CLOUD_INTENSITY",
			FloatChannelId::Ambient => "FLOAT_AMBIENT",
			FloatChannelId::ViewDistance => "FLOAT_VIEW_DISTANCE",
			FloatChannelId::DaylightStrength => "FLOAT_DAYLIGHT_STRENGTH",
			FloatChannelId::Humidity => "FLOAT_HUMIDITY",
		}
	}

	/// The lowest and highest value of the channel.
	pub fn range(self) -> (f32, f32) {
		match self {
			FloatChannelId::Temperature => TEMPERATURE_RANGE,
			FloatChannelId::WindAngleIntensity => WIND_ANGLE_INTENSITY_RANGE,
			FloatChannelId::ViewDistance => VIEW_DISTANCE_RANGE,
			_ => UNIT_RANGE,
		}
	}
}
