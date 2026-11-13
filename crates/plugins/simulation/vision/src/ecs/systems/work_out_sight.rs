//! The could-see and can-see flags of each viewer.

use pz_entities::{Query, Res};
use pz_world::Terrain;

use crate::ecs::components::view_radius::ViewRadius;
use crate::ecs::components::viewer::Viewer;
use crate::logic::client::view_field;
use crate::logic::cone::ViewShape;
use crate::logic::field::SightField;
use crate::logic::tunables::VisionTunables;

/// Works out the flags of the squares round every viewer, for the viewer's field of view this update (V5 to V7, V12).
pub fn work_out_sight(
	terrain: Res<Terrain>,
	tunables: Res<VisionTunables>,
	mut viewers: Query<(&Viewer, &ViewRadius, &ViewShape, &mut SightField)>,
) {
	for (viewer, radius, shape, field) in viewers.iter() {
		*field = view_field(&*terrain.view(), &viewer.0, shape, &tunables.cone, radius.0);
	}
}
