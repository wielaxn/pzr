//! The view of each looking viewer at this update, kept for the flags that are worked out later.

use pz_entities::{Query, Res, Time};

use crate::ecs::components::viewer::Viewer;
use crate::logic::cone::ConeState;
use crate::logic::look::{ViewHistory, ViewMoment};
use crate::logic::tunables::VisionTunables;

/// Notes the place, the cone's axis and the cone value of every viewer that keeps a history, and keeps as many updates as a renewal looks back (VS1 b).
pub fn remember_view_moment(
	time: Res<Time>,
	tunables: Res<VisionTunables>,
	mut viewers: Query<(&Viewer, &ConeState, &mut ViewHistory)>,
) {
	let age = tunables.look.age_updates(time.delta());
	for (viewer, cone, history) in viewers.iter() {
		let moment = ViewMoment {
			position: viewer.0.position,
			axis: viewer.0.cone_axis(),
			cone_degrees: cone.degrees(),
		};
		history.push(moment, age);
	}
}
