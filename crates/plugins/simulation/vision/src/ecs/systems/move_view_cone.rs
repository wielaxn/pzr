//! The smoothing of each viewer's cone value and darkness term.

use pz_entities::{Query, Res};

use crate::ecs::components::viewer::Viewer;
use crate::logic::cone::ConeState;
use crate::logic::tunables::VisionTunables;

/// Moves every viewer's cone one update towards the value its state gives (V17).
pub fn move_view_cone(
	tunables: Res<VisionTunables>,
	mut viewers: Query<(&Viewer, &mut ConeState)>,
) {
	for (viewer, cone) in viewers.iter() {
		cone.update(&viewer.0, &tunables.cone);
	}
}
