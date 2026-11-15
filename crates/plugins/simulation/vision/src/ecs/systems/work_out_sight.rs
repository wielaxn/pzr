//! The could-see and can-see flags of each viewer.

use pz_entities::{Query, Res};
use pz_world::Terrain;

use crate::ecs::components::view_radius::ViewRadius;
use crate::ecs::components::viewer::Viewer;
use crate::logic::client::view_field;
use crate::logic::cone::ViewShape;
use crate::logic::field::SightField;
use crate::logic::refresh::FlagTimer;
use crate::logic::tunables::VisionTunables;

/// Works out the flags of the squares round every viewer, for the viewer's field of view (V5 to V7, V12): every update for a plain viewer, at a
/// renewal only for one with a flag timer, whose flags hold between renewals (VS3). The lines run from the place the field of view is worked out
/// for, which is the place of the renewal's view and not the place of this update (VS1 b).
pub fn work_out_sight(
	terrain: Res<Terrain>,
	tunables: Res<VisionTunables>,
	mut viewers: Query<(&Viewer, &ViewRadius, &ViewShape, Option<&FlagTimer>, &mut SightField)>,
) {
	for (viewer, radius, shape, timer, field) in viewers.iter() {
		if timer.is_some_and(|timer| !timer.is_due()) {
			continue;
		}
		let mut seen_from = viewer.0.clone();
		seen_from.position = shape.origin;
		*field = view_field(&*terrain.view(), &seen_from, shape, &tunables.cone, radius.0);
	}
}
