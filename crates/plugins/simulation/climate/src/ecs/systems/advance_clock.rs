//! The system that moves the game clock by one update's share.

use pz_entities::{Res, ResMut};
use pz_time::UpdatePacing;

use crate::logic::clock::WorldClock;

/// Moves the clock by one update with the raw multiplier now in force (spec body-skills B0, calendar-climate K2 to K4).
pub fn advance_clock(
	pacing: Res<UpdatePacing>,
	mut clock: ResMut<WorldClock>,
) {
	clock.advance(pacing.raw());
}
