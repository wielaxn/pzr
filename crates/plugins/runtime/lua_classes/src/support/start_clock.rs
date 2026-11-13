//! The clock of a game being started (spec/sim/live-start.md LS14): the sandbox start values give the date, the time of day and the day length.

use pz_climate::WorldClock;
use pz_lua::Exception;

use super::host::Host;
use super::world_calls::WorldCalls;

/// Sets the world's clock from the sandbox options (`StartYear`, `StartMonth`, `StartDay`, `StartTime`, `DayLength`) at night 0 and answers it.
pub fn set_clock_from_sandbox(host: &Host) -> Result<WorldClock, Exception> {
	let options = host.options();
	let mut world = host.world_mut()?;
	let mut clock = world.clock_mut();
	clock.apply_start_options(&*options);
	clock.restart();
	Ok(*clock)
}

/// The world's clock as it is now.
pub fn current_clock(host: &Host) -> Result<WorldClock, Exception> {
	let world = host.world()?;
	let clock = *world.clock();
	Ok(clock)
}
