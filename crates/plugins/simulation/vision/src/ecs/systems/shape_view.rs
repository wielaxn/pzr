//! The field of view of each viewer this update.

use pz_entities::{Query, Res};

use crate::ecs::components::viewer::Viewer;
use crate::logic::cone::{ConeState, ViewShape};
use crate::logic::tunables::VisionTunables;

/// Sets every viewer's field of view from its state and its smoothed cone: the axis, the cone value and the near circle.
pub fn shape_view(
	tunables: Res<VisionTunables>,
	mut viewers: Query<(&Viewer, &ConeState, &mut ViewShape)>,
) {
	for (viewer, cone, shape) in viewers.iter() {
		*shape = ViewShape::of(&viewer.0, cone, &tunables);
	}
}
