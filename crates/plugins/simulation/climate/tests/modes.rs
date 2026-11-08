//! The tick rate of each mode and what a second of play does to the clock in each (time and determinism: rules are per second, the
//! mode's tick rate does not change the outcome).

use pz_climate::{ClimatePlugin, WorldClock};
use pz_entities::{App, Runner};
use pz_stages::SimStage;
use pz_time::{SimMode, TimePlugin};

const MODES: [SimMode; 3] = [SimMode::Server, SimMode::Client, SimMode::Solo];
const SERVER_TICKS_PER_SECOND: u32 = 10;
const CLIENT_TICKS_PER_SECOND: u32 = 60;
/// The stock start hour: a clock at exactly 07:00 counts a night at its first update, which moves the world age a day.
const STOCK_START_HOUR: f64 = 9.0;
const DAY_LENGTH_MINUTES: f64 = 90.0;
/// A ninety-minute day is a full day in 5,400 seconds: sixteen game seconds to each second of play.
const GAME_SECONDS_PER_WALL_SECOND: f64 = 16.0;
/// The time of day is a 32-bit float: at 09:00 one tick of a 60 per second client adds a few thousandths of a game second of error.
const CLOCK_ROUNDING_SECONDS: f64 = 0.1;

fn app_in(mode: SimMode) -> Runner {
	let mut app = App::new(&SimStage::ALL);
	let clock = WorldClock::at(0, STOCK_START_HOUR, DAY_LENGTH_MINUTES).expect("a clock");
	app.resources.insert(clock);
	app.add_plugin(TimePlugin::new(mode));
	app.add_plugin(ClimatePlugin);
	app.finish().expect("the climate plugin plans")
}

#[test]
fn a_new_app_starts_at_tick_zero_with_the_clock_it_was_given() {
	let runner = app_in(SimMode::Server);
	assert_eq!(runner.ticks(), 0);
	let clock = runner.resources.read::<WorldClock>().expect("clock");
	assert_eq!(clock.hour_of_day(), STOCK_START_HOUR);
}

#[test]
fn each_mode_has_its_tick_rate() {
	assert_eq!(SimMode::Server.tick_rate().per_second(), SERVER_TICKS_PER_SECOND);
	assert_eq!(SimMode::Client.tick_rate().per_second(), CLIENT_TICKS_PER_SECOND);
	assert_eq!(SimMode::Solo.tick_rate().per_second(), CLIENT_TICKS_PER_SECOND);
}

#[test]
fn one_simulated_second_is_one_rate_of_ticks_and_the_same_game_time_in_every_mode() {
	for mode in MODES {
		let mut runner = app_in(mode);
		let hours_before = runner.resources.read::<WorldClock>().expect("clock").hour_of_day();
		let ticks = u64::from(mode.tick_rate().per_second());
		for _ in 0..ticks {
			runner.tick();
		}
		assert_eq!(runner.ticks(), ticks);
		let hours_after = runner.resources.read::<WorldClock>().expect("clock").hour_of_day();
		let game_seconds = (hours_after - hours_before) * 3600.0;
		assert!(
			(game_seconds - GAME_SECONDS_PER_WALL_SECOND).abs() < CLOCK_ROUNDING_SECONDS,
			"{mode:?}: {game_seconds}"
		);
	}
}
