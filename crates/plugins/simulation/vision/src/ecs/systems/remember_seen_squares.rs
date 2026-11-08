//! What each player has seen.

use pz_entities::{Query, ResMut};

use crate::ecs::components::viewer::Viewer;
use crate::logic::field::SightField;
use crate::logic::memory::SeenMemory;

/// Adds the squares each viewer can see now to that player's seen memory (V20).
pub fn remember_seen_squares(
	mut seen: ResMut<SeenMemory>,
	mut viewers: Query<(&Viewer, &SightField)>,
) {
	for (viewer, field) in viewers.iter() {
		seen.record(viewer.0.player, field);
	}
}
