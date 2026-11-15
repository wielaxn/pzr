//! What each player has seen.

use pz_entities::{Query, ResMut};

use crate::ecs::components::viewer::Viewer;
use crate::logic::field::SightField;
use crate::logic::memory::SeenMemory;
use crate::logic::refresh::FlagTimer;

/// Adds the squares each viewer can see to that player's seen memory (V20): at every update for a plain viewer, at a renewal of the flags for one
/// with a flag timer (the seen flag changes with the can-see flag and not between renewals, VS3).
pub fn remember_seen_squares(
	mut seen: ResMut<SeenMemory>,
	mut viewers: Query<(&Viewer, &SightField, Option<&FlagTimer>)>,
) {
	for (viewer, field, timer) in viewers.iter() {
		if timer.is_some_and(|timer| !timer.is_due()) {
			continue;
		}
		seen.record(viewer.0.player, field);
	}
}
