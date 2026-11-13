//! The look vector of each looking viewer this update.

use pz_entities::Query;

use crate::ecs::components::viewer::Viewer;
use crate::logic::look::LookInputs;

/// Sets the look vector of every viewer that has look inputs to the look angle the animation gave (V37 a): nothing is added to it here.
pub fn set_look_vector(mut viewers: Query<(&LookInputs, &mut Viewer)>) {
	for (inputs, viewer) in viewers.iter() {
		viewer.0.look = inputs.direction();
	}
}
