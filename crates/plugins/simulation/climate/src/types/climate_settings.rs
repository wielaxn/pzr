//! The sandbox options the natural climate reads.

use crate::logic::day_calendar::DayCalendar;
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
	/// The sandbox `ClimateCycle` option: 1 natural weather, 2 none, 3 to 6 endless rain, storm, snow, blizzard (SB-W3).
	pub climate_cycle: u8,
	/// The sandbox `FogCycle` option: 1 the day's fog roll, 2 no fog, 3 endless fog (SB-W4).
	pub fog_cycle: u8,
	/// The client's `fogQuality` option, 0 to 2: it changes three numbers of the climate (spec weather WP15, WP18).
	// pzr:dev D765 the client option `fogQuality` is not read from the options file: the game runs at the default 0
	pub fog_quality: u8,
	/// Whether the program has the weather shader (the client does, the dedicated server does not): the fog's desaturation, fog colour and
	/// the global light intensity differ (spec weather WP15, WP18).
	pub client_weather_shader: bool,
	/// How the weather counts days when it looks back at midnights (owner decision sim.weather.dst.001: the host's zone, as the stock).
	pub day_calendar: DayCalendar,
}

impl Default for ClimateSettings {
	fn default() -> Self {
		ClimateSettings {
			rain: DEFAULT_RAIN_OPTION,
			temperature: DEFAULT_TEMPERATURE_SETTING,
			climate_cycle: NORMAL_CYCLE,
			fog_cycle: NORMAL_CYCLE,
			fog_quality: DEFAULT_FOG_QUALITY,
			client_weather_shader: false,
			day_calendar: DayCalendar::default(),
		}
	}
}

/// The `ClimateCycle` and `FogCycle` value of natural weather.
const NORMAL_CYCLE: u8 = 1;
/// The `fogQuality` the client has when nothing sets it.
const DEFAULT_FOG_QUALITY: u8 = 0;

/// The sandbox option names the climate reads.
const CLIMATE_CYCLE_OPTION: &str = "ClimateCycle";
const FOG_CYCLE_OPTION: &str = "FogCycle";
const RAIN_OPTION: &str = "Rain";
const TEMPERATURE_OPTION: &str = "Temperature";

impl ClimateSettings {
	/// The settings the sandbox options give; an option the source lacks keeps its default.
	pub fn from_options(options: &dyn StartOptions) -> ClimateSettings {
		let defaults = ClimateSettings::default();
		let pick = |name: &str, default: u8| {
			options
				.sandbox_whole(name)
				.and_then(|value| u8::try_from(value).ok())
				.unwrap_or(default)
		};
		ClimateSettings {
			rain: pick(RAIN_OPTION, defaults.rain),
			temperature: pick(TEMPERATURE_OPTION, defaults.temperature),
			climate_cycle: pick(CLIMATE_CYCLE_OPTION, defaults.climate_cycle),
			fog_cycle: pick(FOG_CYCLE_OPTION, defaults.fog_cycle),
			..defaults
		}
	}
}
