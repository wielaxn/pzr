//! Canvas: the vision polygon and the light grids go with the frame the draws made.

use pz_entities::In;

use crate::ecs::handoffs::{DrawnFrame, PictureLights, VisionShadowMade};

/// The frame carries the polygon's shadow when the picture has one, and the light grids its draws were coloured with.
pub fn attach_vision_shadow(
	drawn: In<DrawnFrame>,
	shadow: In<VisionShadowMade>,
	lights: In<PictureLights>,
) {
	if !drawn.is_made() {
		return;
	}
	let mut frame = drawn.take();
	frame.vision_shadow = shadow.0.clone();
	frame.square_lights = lights.0.clone();
	drawn.put(frame);
}
