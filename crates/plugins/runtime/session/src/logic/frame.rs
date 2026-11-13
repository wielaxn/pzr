//! One frame of a session: the pause, the speed and the updates the frame's time asks for (spec/sim/live-start.md LS22, LS24).

use std::time::Duration;

use pz_entities::{Frame, Runner};
use pz_lua_api::{GameSpeed, LuaTickCount, fire_paused_tick};
use pz_time::UpdatePacing;

/// Runs one frame: the speed's factor scales the clock and every rate of the updates; a paused game runs no update, only `OnTickEvenPaused(0)`, and the
/// frame's leftover time is kept for the resume. `elapsed` is the real time since the last frame.
pub fn run_frame(
	runner: &mut Runner,
	elapsed: Duration,
	speed: GameSpeed,
) -> Frame {
	if let Some(mut pacing) = runner.resources.write::<UpdatePacing>() {
		pacing.set_speed_factor(speed.factor);
	}
	if speed.is_paused() {
		fire_paused_tick(&mut runner.world, &runner.resources);
		return runner.run_frame(Duration::ZERO);
	}
	runner.run_frame(elapsed)
}

/// The updates the Lua has been told about: the count `OnTick` carries.
pub fn ticks_told_to_lua(runner: &Runner) -> u64 {
	runner.resources.read::<LuaTickCount>().map_or(0, |count| count.0)
}
