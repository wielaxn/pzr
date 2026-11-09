//! Update stage (O1): the shown zoom walks toward its target (Z3, Z4); the step is the same in a paused game.

use pz_entities::{In, Out, ResMut};

use crate::ecs::handoffs::{SampledInput, ZoomMoved};
use crate::logic::zoom_state::{MULTIPLIER_PER_SECOND, ZoomState};

pub fn step_zoom(
	sampled: In<SampledInput>,
	mut zoom: ResMut<ZoomState>,
	mut moved: Out<ZoomMoved>,
) {
	zoom.step(MULTIPLIER_PER_SECOND * sampled.value().frame_seconds);
	moved.0 = Some(zoom.reported());
}
