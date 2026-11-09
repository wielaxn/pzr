//! Update stage (O1): a change of the window's size returns every zoom and target to 1.0 (Z8); the first size seen is the size at load (Z9).

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::SampledInput;
use crate::logic::zoom_state::ZoomState;

pub fn reset_zoom_on_resize(
	sampled: In<SampledInput>,
	mut zoom: ResMut<ZoomState>,
) {
	zoom.notice_window_size(sampled.value().window);
}
