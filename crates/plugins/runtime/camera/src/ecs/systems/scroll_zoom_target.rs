//! Update stage (O1): the wheel and the zoom keys move the zoom's target one level (Z2, Z7).

use pz_entities::{In, Res, ResMut};

use crate::ecs::handoffs::SampledInput;
use crate::ecs::resources::follow::CameraWorld;
use crate::logic::zoom_state::ZoomState;

pub fn scroll_zoom_target(
	sampled: In<SampledInput>,
	world: Res<CameraWorld>,
	mut zoom: ResMut<ZoomState>,
) {
	let input = sampled.value();
	zoom.scroll(input.wheel_del);
	// Z7b: the zoom keys do nothing while a text box is edited or the game is paused (the wheel works in both).
	if !world.text_entry && !world.game_paused {
		zoom.scroll(input.key_del);
	}
}
