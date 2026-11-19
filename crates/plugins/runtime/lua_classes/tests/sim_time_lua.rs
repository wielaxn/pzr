//! The calendar and night-count cases (spec `spec/sim/calendar-climate.md` part 1, 466 cases) run through the Lua API:
//! the stock runner Lua on the engine, compared with the recorded oracle results. Harness: `sim_time_lua`.
//!
//! The cases use the clock (`GameTime`), the sandbox option objects and the clock's calendar object; none uses the
//! climate manager, which is not built (its cases are `temperature/*`, outside this harness).

mod sim_lua;

use pz_probe_kit::sim_cases::finish;
use sim_lua::{Inputs, run_case_file};

const HARNESS: &str = "sim_time_lua";

fn run(file: &str) {
	let group = run_case_file(&Inputs::without_items(), "time", file, &format!("time/{file}"));
	finish(HARNESS, &group);
}

// ledger: sim.clock.startoptions.001
#[test]
fn time_start_options() {
	run("start");
}

// ledger: sim.clock.step.001
#[test]
fn time_step() {
	run("step");
}

#[test]
fn time_midnight() {
	run("midnight");
}

// ledger: sim.clock.nights.001
#[test]
fn time_nights() {
	run("nights");
}

#[test]
fn time_age() {
	run("age");
}

// ledger: sim.clock.calendar.001
#[test]
fn time_calendar_object() {
	run("calendar");
}

#[test]
fn time_long_runs() {
	run("long");
}
