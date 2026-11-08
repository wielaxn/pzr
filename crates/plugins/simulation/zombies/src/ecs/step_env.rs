//! The shared inputs of one update, put together from the resources a system reads.

use pz_core::{CLIENT_TICK_RATE, Tick, TickRate};
use pz_entities::Time;
use pz_world::WorldView;

use crate::logic::sound::Sound;
use crate::logic::step::{PlayerPoint, StepEnv};
use crate::logic::tunables::ZombieTunables;

/// What the rules of one zombie read in the tick the clock is in.
pub fn step_env<'a>(
	time: &Time,
	tunables: &'a ZombieTunables,
	world: &'a dyn WorldView,
	(players, sounds): (&'a [PlayerPoint], &'a [Sound]),
) -> StepEnv<'a> {
	StepEnv {
		tick: Tick(time.ticks()),
		rate: tick_rate_of(time),
		tunables,
		world,
		players,
		sounds,
	}
}

/// The tick rate the clock runs at, as the rules count it.
pub(crate) fn tick_rate_of(time: &Time) -> TickRate {
	TickRate::new(time.tick_rate().round() as u32).unwrap_or(CLIENT_TICK_RATE)
}
