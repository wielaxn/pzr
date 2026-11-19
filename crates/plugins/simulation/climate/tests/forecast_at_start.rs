//! The forecast's weather events wait for the loop when the world starts, before the manager's first update (live-start LS8 step 7).

use pz_climate::ClimateManager;
use pz_climate::types::clock_reading::ClockReading;
use pz_core::CalendarDate;

const START: CalendarDate = CalendarDate {
	year: 1993,
	month: 6,
	day: 8,
};

fn reading() -> ClockReading {
	ClockReading {
		date: START,
		hour_of_day: 9.0,
		age_hours: 2.0,
	}
}

#[test]
fn the_forecast_made_at_the_start_queues_its_events_and_the_first_update_adds_none_for_it() {
	let mut manager = ClimateManager::from_seed(1);
	manager.make_forecast_at_start(&reading());
	let at_start = manager.take_weather_events();
	assert!(!at_start.is_empty(), "the forecast's periods are announced when the world starts");
	manager.update(&reading());
	let later = manager.take_weather_events();
	assert!(
		later.len() < at_start.len(),
		"the first update does not make the forecast again ({} then {})",
		at_start.len(),
		later.len()
	);
}

#[test]
fn a_forecast_made_at_the_start_is_the_one_the_first_update_would_have_made() {
	let mut early = ClimateManager::from_seed(1);
	early.make_forecast_at_start(&reading());
	early.update(&reading());
	let mut plain = ClimateManager::from_seed(1);
	plain.update(&reading());
	assert_eq!(format!("{:?}", early.forecaster()), format!("{:?}", plain.forecaster()));
}

#[test]
fn a_manager_with_the_generator_off_makes_no_forecast_at_the_start() {
	let mut manager = ClimateManager::from_seed(1);
	manager.set_weather_generation_enabled(false);
	manager.make_forecast_at_start(&reading());
	assert!(manager.take_weather_events().is_empty());
}
