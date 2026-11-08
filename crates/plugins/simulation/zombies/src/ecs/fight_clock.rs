//! The clock the fight rules read, put together from the app's time.

use pz_core::Tick;
use pz_entities::Time;

use crate::ecs::step_env::tick_rate_of;
use crate::logic::fight::cycle::FightClock;

/// The tick being run and the rate it runs at.
pub fn fight_clock(time: &Time) -> FightClock {
	FightClock {
		now: Tick(time.ticks()),
		rate: tick_rate_of(time),
	}
}
