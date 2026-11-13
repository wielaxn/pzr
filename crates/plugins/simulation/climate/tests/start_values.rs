//! The climate of the stock's solo starts (live-start LS18): at 09:00 on 9 July 1993 in four different worlds. The worlds' noise offsets are not
//! known, so each test starts from the air-mass temperature the stock measured and checks the rest of the chain.

mod support;

use pz_climate::logic::natural_climate::{
	base_temperature, cloud_intensity, daylight_strength, lagged_temperature, night_strength,
};
use pz_climate::logic::season_fit::season_day;
use pz_climate::logic::temperature_setting::TemperatureRange;
use pz_core::CalendarDate;

const START: CalendarDate = CalendarDate {
	year: 1993,
	month: 6,
	day: 8,
};
const START_HOUR: f64 = 9.0;
/// The fitted mean and the fog-free chain stay this close to the measured temperature (degrees): a worlds' fog does not move it.
const TEMPERATURE_TOLERANCE: f64 = 0.05;
const CHANNEL_TOLERANCE: f64 = 3e-3;

#[test]
fn the_start_temperature_follows_from_the_measured_air_mass() {
	let starts = support::start_snapshots();
	if starts.is_empty() {
		eprintln!("skipped: no s0 run under .local/ui");
		return;
	}
	let range = TemperatureRange::for_setting(3);
	let today = season_day(START, 0, range);
	let tomorrow = season_day(START, 1, range);
	for start in &starts {
		let air =
			start["climate.getAirMassTemperature"].as_f64().expect("the air mass temperature");
		let base = base_temperature(START_HOUR, &today, &tomorrow, air);
		let temperature = lagged_temperature(base, START_HOUR, &today);
		let measured = start["climate.getTemperature"].as_f64().expect("the temperature");
		assert!(
			(temperature - measured).abs() < TEMPERATURE_TOLERANCE,
			"{temperature} against {measured}"
		);
		let measured_base =
			start["climate.getBaseTemperature"].as_f64().expect("the base temperature");
		assert!(
			(base - measured_base).abs() < TEMPERATURE_TOLERANCE,
			"{base} against {measured_base}"
		);
	}
}

#[test]
fn the_start_daylight_and_cloud_follow_from_the_measured_wind() {
	let starts = support::start_snapshots();
	if starts.is_empty() {
		eprintln!("skipped: no s0 run under .local/ui");
		return;
	}
	let range = TemperatureRange::for_setting(3);
	let today = season_day(START, 0, range);
	let tomorrow = season_day(START, 1, range);
	let share =
		(1.0 - START_HOUR / 24.0) * today.day_share + START_HOUR / 24.0 * tomorrow.day_share;
	let night = night_strength(START_HOUR, &today);
	assert_eq!(night, 0.0);
	for start in &starts {
		let wind = start["climate.getWindIntensity"].as_f64().expect("the wind");
		let measured_daylight =
			start["climate.getDayLightStrength"].as_f64().expect("the daylight");
		assert!(
			(daylight_strength(night, share, wind) - measured_daylight).abs() < CHANNEL_TOLERANCE
		);
		let fog = start["climate.getFogIntensity"].as_f64().expect("the fog");
		if fog == 0.0 {
			let measured_cloud = start["climate.getCloudIntensity"].as_f64().expect("the cloud");
			assert!((cloud_intensity(wind, night) - measured_cloud).abs() < CHANNEL_TOLERANCE);
		}
	}
}
