//! Movement stage: the added pain falls (spec movement-combat V7).

use pz_entities::{Query, Res};
use pz_time::UpdatePacing;

use crate::logic::body_parts::Injuries;

/// Lets every character's added pain fall by this update's share, after the speed variables saw it before the decrease.
pub fn decay_added_pain(
	pacing: Res<UpdatePacing>,
	mut characters: Query<&mut Injuries>,
) {
	for injuries in characters.iter() {
		injuries.decay_added_pain(pacing.raw() as f32);
	}
}
