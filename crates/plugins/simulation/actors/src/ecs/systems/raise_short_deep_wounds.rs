//! Movement stage: a short deep-wound time is raised (spec movement-combat V6).

use pz_entities::Query;

use crate::logic::body_parts::Injuries;

/// Raises a deep-wound time that is shorter than the least it can be, before the speed variables are worked out.
pub fn raise_short_deep_wounds(mut characters: Query<&mut Injuries>) {
	for injuries in characters.iter() {
		injuries.raise_short_deep_wounds();
	}
}
