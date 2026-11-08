//! The clock on the scheduler: one update's share per tick, the night count at seven, the world age published after the clock moves.

use pz_climate::{ClimatePlugin, WorldClock};
use pz_entities::{App, Runner};
use pz_stages::{SimStage, WorldAgeHours};
use pz_time::{SimMode, TimePlugin, UpdatePacing};

const SERVER_RAW_MULTIPLIER: f64 = 4.8;
const TICKS: u64 = 200;

fn climate_app(clock: Option<WorldClock>) -> Runner {
	let mut app = App::new(&SimStage::ALL);
	if let Some(clock) = clock {
		app.resources.insert(clock);
	}
	app.add_plugin(TimePlugin::new(SimMode::Server));
	app.add_plugin(ClimatePlugin);
	app.finish().expect("the climate plugin plans")
}

#[test]
fn every_tick_moves_the_clock_by_the_servers_share() {
	let mut runner = climate_app(None);
	let mut expected = *runner.resources.read::<WorldClock>().unwrap();
	for _ in 0..TICKS {
		runner.tick();
		expected.advance(SERVER_RAW_MULTIPLIER);
	}
	assert_eq!(*runner.resources.read::<WorldClock>().unwrap(), expected);
	let age = runner.resources.read::<WorldAgeHours>().unwrap();
	assert_eq!(age.0, expected.age_hours());
}

#[test]
fn the_pacing_resource_holds_the_steady_server_multiplier() {
	let runner = climate_app(None);
	let pacing = runner.resources.read::<UpdatePacing>().unwrap();
	assert!((pacing.raw() - SERVER_RAW_MULTIPLIER).abs() < 1e-9);
}

#[test]
fn the_night_count_goes_up_when_the_clock_passes_seven() {
	// a clock a few updates short of 07:00 counts the night within the run
	let clock = WorldClock::at(2, 6.9999, 90.0).unwrap();
	let mut runner = climate_app(Some(clock));
	for _ in 0..TICKS {
		runner.tick();
	}
	assert_eq!(runner.resources.read::<WorldClock>().unwrap().nights_survived(), 3);
}

#[test]
fn a_host_clock_is_kept_and_the_world_age_follows_it() {
	let clock = WorldClock::at(3, 13.5, 90.0).unwrap();
	let mut runner = climate_app(Some(clock));
	runner.tick();
	let age = runner.resources.read::<WorldAgeHours>().unwrap();
	assert!((age.0 - 78.5).abs() < 1e-3);
}

#[test]
fn the_age_is_published_after_the_clock_moves() {
	let runner = climate_app(None);
	let order = runner.order(SimStage::Clock);
	let position = |name: &str| order.iter().position(|n| *n == name).unwrap();
	assert!(position("climate::advance_clock") < position("climate::derive_world_age"));
	assert!(position("time::pace_update") < position("climate::advance_clock"));
}
