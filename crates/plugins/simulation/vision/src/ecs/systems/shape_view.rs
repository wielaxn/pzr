//! The field of view of each viewer this update.

use pz_entities::{Query, Res};

use crate::ecs::components::viewer::Viewer;
use crate::logic::cone::{ConeState, ViewShape};
use crate::logic::refresh::FlagTimer;
use crate::logic::tunables::VisionTunables;

/// Sets every viewer's field of view from its state and its smoothed cone: the axis, the cone value and the near circle. A viewer that keeps a flag
/// timer is shown the view the last renewal was worked out from (its place, axis and cone value of some updates ago) and keeps that shape between
/// renewals (VS1, VS3).
pub fn shape_view(
	tunables: Res<VisionTunables>,
	mut viewers: Query<(&Viewer, &ConeState, Option<&FlagTimer>, &mut ViewShape)>,
) {
	for (viewer, cone, timer, shape) in viewers.iter() {
		let now = ViewShape::of(&viewer.0, cone, &tunables);
		*shape = match timer {
			None => now,
			Some(timer) if !timer.is_due() => continue,
			Some(timer) => match timer.worked_from() {
				Some(moment) => now.lagged_to(moment),
				None => now,
			},
		};
	}
}
