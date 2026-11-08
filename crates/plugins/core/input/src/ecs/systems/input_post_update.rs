//! Input stage, last: the frame's raw events are dropped.

use pz_entities::ResMut;

use crate::ecs::resources::raw_input::ResourceRawInput;

pub fn input_post_update(mut raw_input: ResMut<ResourceRawInput>) {
	raw_input.events.clear();
}
