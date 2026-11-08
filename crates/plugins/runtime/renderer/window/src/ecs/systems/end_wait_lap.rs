//! Last stage: ends the step of the pass that waited for events and did the input.

use pz_entities::ResMut;

use crate::ecs::resources::frame_laps::FrameLaps;
use crate::logic::timing::WAIT_STEP;

pub fn end_wait_lap(mut laps: ResMut<FrameLaps>) {
	laps.0.lap(WAIT_STEP);
}
