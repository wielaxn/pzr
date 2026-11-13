//! The field of view of each viewer this update.

use pz_entities::{Query, Res};

use crate::ecs::components::viewer::Viewer;
use crate::logic::cone::{ConeState, ViewShape};
use crate::logic::look::ViewHistory;
use crate::logic::tunables::VisionTunables;

/// Sets every viewer's field of view from its state and its smoothed cone: the axis, the cone value and the near circle. A viewer that keeps
/// a history is shown what the view was some updates ago (V37 c): its place, axis and cone value are those of that update.
pub fn shape_view(
	tunables: Res<VisionTunables>,
	mut viewers: Query<(&Viewer, &ConeState, Option<&ViewHistory>, &mut ViewShape)>,
) {
	for (viewer, cone, history, shape) in viewers.iter() {
		let now = ViewShape::of(&viewer.0, cone, &tunables);
		*shape = match history.and_then(|history| history.lagged(&tunables.look)) {
			Some(moment) => now.lagged_to(moment),
			None => now,
		};
	}
}
