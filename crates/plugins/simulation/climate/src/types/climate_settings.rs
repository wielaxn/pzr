//! The sandbox options the natural climate reads.

use crate::logic::start_options::StartOptions;
use crate::logic::temperature_setting::DEFAULT_TEMPERATURE_SETTING;
use crate::logic::tunables::DEFAULT_RAIN_OPTION;

/// The options of the world that move the natural climate (spec calendar-climate C2 and C5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClimateSettings {
	/// The sandbox `Rain` option, 1 to 5: the air mass's noise period.
	pub rain: u8,
	/// The sandbox `Temperature` option, 1 to 5: the coldest and hottest temperature of the year.
	pub temperature: u8,
}

impl Default for ClimateSettings {
	fn default() -> Self {
		ClimateSettings {
			rain: DEFAULT_RAIN_OPTION,
			temperature: DEFAULT_TEMPERATURE_SETTING,
		}
	}
}

/// The sandbox option names the climate reads.
const RAIN_OPTION: &str = "Rain";
const TEMPERATURE_OPTION: &str = "Temperature";

impl ClimateSettings {
	/// The settings the sandbox options give; an option the source lacks keeps its default.
	pub fn from_options(options: &dyn StartOptions) -> ClimateSettings {
		let defaults = ClimateSettings::default();
		let pick = |name: &str, default: u8| {
			options.sandbox_whole(name).and_then(|value| u8::try_from(value).ok()).unwrap_or(default)
		};
		ClimateSettings {
			rain: pick(RAIN_OPTION, defaults.rain),
			temperature: pick(TEMPERATURE_OPTION, defaults.temperature),
		}
	}
}
