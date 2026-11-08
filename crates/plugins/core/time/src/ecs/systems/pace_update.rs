//! The system that works out the multiplier of the update that is about to run.

use std::time::Duration;

use pz_entities::ResMut;

use crate::logic::multiplier::UpdatePacing;

/// Takes in the interval of this update, which on the fixed tick is the nominal one, so the multiplier is the steady one (a stall is
/// a test or a host feeding [`UpdatePacing::observe_interval`] with a longer interval before the tick).
pub fn pace_update(mut pacing: ResMut<UpdatePacing>) {
	let on_schedule: Duration = pacing.nominal_interval();
	pacing.observe_interval(on_schedule);
}
