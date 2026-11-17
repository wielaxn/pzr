//! What a script sets on a copy of the manager reaches the manager the simulation runs (D764), and what the ground shows of the snow (draw WD10).

use pz_climate::ClimateManager;
use pz_climate::types::clock_reading::ClockReading;
use pz_climate::types::float_channel_id::FloatChannelId;
use pz_core::CalendarDate;

const SUMMER: CalendarDate = CalendarDate {
	year: 1993,
	month: 6,
	day: 8,
};
const WINTER: CalendarDate = CalendarDate {
	year: 1993,
	month: 0,
	day: 14,
};

fn reading(date: CalendarDate) -> ClockReading {
	reading_at(date, 2.0)
}

fn reading_at(
	date: CalendarDate,
	age_hours: f64,
) -> ClockReading {
	ClockReading {
		date,
		hour_of_day: 9.0 + (age_hours - 2.0),
		age_hours,
	}
}

fn updated(date: CalendarDate) -> ClimateManager {
	let mut manager = ClimateManager::from_seed(1);
	manager.update(&reading(date));
	manager
}

#[test]
fn an_admin_value_a_script_set_reaches_the_manager_and_the_natural_value_stays() {
	let mut manager = updated(SUMMER);
	let natural_fog = manager.float(FloatChannelId::FogIntensity).internal();
	let mut copy = manager.clone();
	copy.float_mut(FloatChannelId::FogIntensity).set_admin_enabled(true);
	copy.float_mut(FloatChannelId::FogIntensity).set_admin_value(0.7);
	copy.float_mut(FloatChannelId::CloudIntensity).set_internal(0.99);
	manager.adopt_script_changes(&copy);
	assert_eq!(manager.value(FloatChannelId::FogIntensity), 0.7);
	assert_eq!(manager.float(FloatChannelId::FogIntensity).internal(), natural_fog);
	assert_ne!(manager.float(FloatChannelId::CloudIntensity).internal(), 0.99, "the climate's own value is not a script's to set");
}

#[test]
fn a_period_a_script_started_runs_in_the_manager() {
	let mut manager = updated(SUMMER);
	manager.take_weather_events();
	let mut copy = manager.clone();
	assert!(copy.trigger_custom_weather(&reading(SUMMER), 0.8, true));
	assert!(!manager.weather().is_running());
	manager.adopt_script_changes(&copy);
	assert!(manager.weather().is_running());
	assert_eq!(manager.take_weather_events().len(), 1, "the start event of the period is queued once");
}

#[test]
fn the_ground_shows_snow_in_winter_or_when_it_is_forced() {
	let mut manager = updated(WINTER);
	manager.set_force_snow(true);
	manager.update(&reading_at(WINTER, 3.0));
	let target = manager.snow_ground().target();
	assert!(target > 0, "forced snow holds a fraction");
	assert_eq!(manager.ground_snow_shown(WINTER), Some(target));
	let mut summer = updated(SUMMER);
	summer.set_force_snow(true);
	summer.update(&reading_at(SUMMER, 3.0));
	assert_eq!(summer.ground_snow_shown(SUMMER), Some(summer.snow_ground().target()), "forced snow shows in any season");
}

#[test]
fn a_thawed_ground_in_summer_shows_no_snow() {
	let manager = updated(SUMMER);
	assert_eq!(manager.ground_snow_shown(SUMMER), None);
}
