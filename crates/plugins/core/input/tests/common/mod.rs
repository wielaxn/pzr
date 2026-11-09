//! Shared set-up of the input plugin's tests: an app with the plugin, and frames run with a clock set by hand (no test sleeps).

use pz_entities::{App, Runner};
use pz_input::{
	DeviceId, InputPlugin, PhysicalKey, RawInputEvent, ResourceActionState, ResourceInputClock,
	ResourceInputMap, ResourceInputTimingConfig, ResourceRawInput,
};
use pz_stages::FrameStage;

pub fn input_runner() -> Runner {
	let mut app = App::new(&FrameStage::ALL);
	app.add_plugin(InputPlugin);
	app.finish().expect("the input plugin plans")
}

/// Runs one frame that starts at `now_ms`.
pub fn run_frame(
	runner: &mut Runner,
	now_ms: f64,
) {
	runner.resources.write::<ResourceInputClock>().expect("clock").begin_frame(now_ms);
	runner.tick();
}

pub fn push(
	runner: &Runner,
	event: RawInputEvent,
) {
	runner.resources.write::<ResourceRawInput>().expect("raw input").events.push(event);
}

pub fn button(
	key: PhysicalKey,
	pressed: bool,
	timestamp: f64,
	device: DeviceId,
) -> RawInputEvent {
	RawInputEvent::button(key, pressed, timestamp, device)
}

pub fn bind(
	runner: &Runner,
	bind_with: impl FnOnce(&mut ResourceInputMap),
) {
	bind_with(&mut runner.resources.write::<ResourceInputMap>().expect("input map"));
}

pub fn with_state<T>(
	runner: &Runner,
	read: impl FnOnce(&ResourceActionState) -> T,
) -> T {
	read(&runner.resources.read::<ResourceActionState>().expect("action state"))
}

/// The quick limits the el tests used: a tap within 15 ms, a hold from 30 ms, a double tap within 30 ms.
#[allow(dead_code)] // only the gesture tests need it
pub fn fast_timing(runner: &Runner) {
	let mut timing = runner.resources.write::<ResourceInputTimingConfig>().expect("timing");
	timing.max_tap_duration_ms = 15;
	timing.min_hold_duration_ms = 30;
	timing.max_double_tap_interval_ms = 30;
}
