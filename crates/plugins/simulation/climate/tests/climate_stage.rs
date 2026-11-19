//! The climate manager on the scheduler: zero before its first update, live after it, one update a game minute, and the tick that waits for
//! the loop one update after the minute turned (live-start LS18, LS21).

use pz_climate::types::clock_reading::ClockReading;
use pz_climate::types::float_channel_id::FloatChannelId;
use pz_climate::{ClimateManager, ClimatePlugin, WorldClock};
use pz_core::CalendarDate;
use pz_entities::{App, Runner};
use pz_stages::SimStage;
use pz_time::{SimMode, TimePlugin};

fn climate_app() -> Runner {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(TimePlugin::new(SimMode::Server));
	app.add_plugin(ClimatePlugin);
	app.finish().expect("the climate plugin plans")
}

fn start_reading() -> ClockReading {
	ClockReading {
		date: CalendarDate {
			year: 1993,
			month: 6,
			day: 8,
		},
		hour_of_day: 9.0,
		age_hours: 2.0,
	}
}

#[test]
fn every_channel_reads_zero_before_the_first_update() {
	let manager = ClimateManager::from_seed(1);
	assert!(!manager.is_updated());
	for id in FloatChannelId::ALL {
		assert_eq!(manager.value(id), 0.0, "{}", id.name());
	}
	assert_eq!(manager.windspeed_kph(), 0.0);
}

// ledger: sim.climate.channels.001
#[test]
fn the_first_update_makes_the_channels_live() {
	let mut manager = ClimateManager::from_seed(1);
	assert!(manager.update(&start_reading()));
	assert!(manager.is_updated());
	let temperature = manager.value(FloatChannelId::Temperature);
	assert!((8.0..30.0).contains(&temperature), "{temperature}");
	assert!(manager.value(FloatChannelId::DaylightStrength) > 0.7);
	assert_eq!(manager.value(FloatChannelId::NightStrength), 0.0);
	assert!(!manager.is_raining());
	assert!(manager.take_minute_tick());
	assert!(!manager.take_minute_tick());
}

#[test]
fn the_manager_works_once_for_a_game_minute() {
	let mut manager = ClimateManager::from_seed(1);
	let mut reading = start_reading();
	assert!(manager.update(&reading));
	reading.age_hours += 0.5 / 60.0;
	assert!(!manager.update(&reading), "half a minute later nothing changes");
	reading.age_hours += 0.6 / 60.0;
	assert!(manager.update(&reading), "the next minute works");
}

#[test]
fn an_admin_value_is_read_at_once_and_the_wind_speed_follows_at_the_next_tick() {
	let mut manager = ClimateManager::from_seed(1);
	let mut reading = start_reading();
	manager.update(&reading);
	manager.float_mut(FloatChannelId::WindIntensity).set_admin_value(0.5);
	manager.float_mut(FloatChannelId::WindIntensity).set_admin_enabled(true);
	assert_eq!(manager.value(FloatChannelId::WindIntensity), 0.5);
	assert_ne!(manager.windspeed_kph(), 60.0);
	reading.age_hours += 1.0 / 60.0;
	manager.update(&reading);
	assert_eq!(manager.windspeed_kph(), 60.0);
}

#[test]
fn the_night_is_dark_and_the_day_is_light() {
	let mut manager = ClimateManager::from_seed(1);
	let mut reading = start_reading();
	reading.hour_of_day = 2.0;
	reading.age_hours = 19.0;
	manager.update(&reading);
	assert_eq!(manager.value(FloatChannelId::NightStrength), 1.0);
	assert_eq!(manager.value(FloatChannelId::DaylightStrength), 0.0);
}

#[test]
fn the_plugin_makes_the_manager_and_updates_it_in_the_climate_stage() {
	let mut runner = climate_app();
	assert!(!runner.resources.read::<ClimateManager>().unwrap().is_updated());
	runner.tick();
	assert!(runner.resources.read::<ClimateManager>().unwrap().is_updated());
	let order = runner.order(SimStage::Climate);
	assert!(order.contains(&"climate::update_climate"));
}

#[test]
fn a_game_minute_gives_one_tick_and_it_comes_one_update_after_the_clock_turned() {
	let mut runner = climate_app();
	let mut ticks = 0;
	let mut ticks_by_update = Vec::new();
	let clock_minutes = |runner: &Runner| {
		(runner.resources.read::<WorldClock>().unwrap().age_hours() * 60.0).floor() as i64
	};
	let mut last_minute = clock_minutes(&runner);
	for update in 0..400 {
		runner.tick();
		let minute_now = clock_minutes(&runner);
		let waiting = runner.resources.write::<ClimateManager>().unwrap().take_minute_tick();
		if waiting {
			ticks += 1;
			ticks_by_update.push((update, minute_now != last_minute));
		}
		last_minute = minute_now;
	}
	assert!(ticks > 1);
	// the tick of a minute is never in the update that turned it (but in the one after), except the very first update
	assert!(
		ticks_by_update.iter().skip(1).all(|&(_, turned_now)| !turned_now),
		"{ticks_by_update:?}"
	);
}
