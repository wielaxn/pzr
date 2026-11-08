//! Characters stage: the weight the moodles take off the next carrying limit (spec body-skills S1).

use pz_entities::Query;

use crate::ecs::components::character::CarryState;
use crate::logic::carrying::moodle_weight_reduction;
use crate::logic::moodles::Moodles;

/// Keeps, for every character, the weight its moodles take off, for the next update's carrying limit.
pub fn remember_moodle_weight_reduction(mut characters: Query<(&Moodles, &mut CarryState)>) {
	for (moodles, carry) in characters.iter() {
		carry.last_moodle_reduction = moodle_weight_reduction(moodles);
	}
}
