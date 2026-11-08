//! The run loops of a program that ticks an app by itself: against the wall clock at a fixed rate until a signal or a deadline, or a
//! number of ticks back to back.
//!
//! The loops are the only place real time enters (`Runner::run_frame` takes it as an argument); a program that needs more done around a
//! frame (a socket's clock, a log) implements [`Driven`] for the thing that owns its runner.

use std::time::{Duration, Instant};

use pz_entities::{Runner, Stepping};

use crate::ecs::shutdown::Signals;

/// The longest sleep between looks at the clock, so a signal is seen promptly.
const IDLE_SLEEP: Duration = Duration::from_millis(2);
/// How often [`LoopHooks::each_second`] is called.
const SECOND: Duration = Duration::from_secs(1);

/// What a loop drives: something that owns the runner, and what a program does around the frames. Every method but the first has a
/// default that does nothing.
pub trait Driven {
	/// The app the loop ticks.
	fn runner_mut(&mut self) -> &mut Runner;

	/// Before a frame of a real-time loop, or before a tick of a counted one (`simulated_millis` is then the simulated time).
	fn before_frame(
		&mut self,
		_simulated_millis: Option<u64>,
	) {
	}

	/// After a frame or a tick.
	fn after_frame(&mut self) {}

	/// About once a second of a real-time loop.
	fn each_second(&mut self) {}
}

/// How a real-time loop runs and when it ends.
#[derive(Debug, Clone, Copy)]
pub struct RealTime {
	/// Ticks a second.
	pub tick_rate: f64,
	/// Whole ticks one pass may run to catch up; the rest of a long stall is dropped.
	pub max_catch_up: u32,
	/// Stop after this long, when set.
	pub deadline: Option<Duration>,
}

/// Ticks the app at a fixed rate against the wall clock until the signals say stop or the deadline comes.
pub fn run_real_time(
	driven: &mut impl Driven,
	how: RealTime,
	signals: &Signals,
) {
	driven.runner_mut().set_stepping(Stepping::Fixed {
		tick_rate: how.tick_rate,
		max_catch_up: how.max_catch_up,
	});
	let begun = Instant::now();
	let mut last_pass = begun;
	let mut last_second = begun;
	while !signals.stop_requested()
		&& how.deadline.is_none_or(|deadline| begun.elapsed() < deadline)
	{
		let now = Instant::now();
		driven.before_frame(None);
		driven.runner_mut().run_frame(now.duration_since(last_pass));
		last_pass = now;
		driven.after_frame();
		if last_second.elapsed() >= SECOND {
			driven.each_second();
			last_second = Instant::now();
		}
		std::thread::sleep(IDLE_SLEEP);
	}
}

/// Runs `ticks` ticks back to back, the time of tick `n` being `n * millis_per_tick` simulated milliseconds.
pub fn run_ticks(
	driven: &mut impl Driven,
	ticks: u64,
	millis_per_tick: u64,
) {
	for tick in 0..ticks {
		driven.before_frame(Some(tick * millis_per_tick));
		driven.runner_mut().tick();
		driven.after_frame();
	}
}
