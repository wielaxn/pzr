//! Input stage: the clock is read, and what lasts one frame is cleared.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::action_state::ResourceActionState;
use crate::ecs::resources::clock::ResourceInputClock;
use crate::ecs::resources::tracking_state::ResourceInputTrackingState;
use crate::logic::action_state::action_state_pre_update;

pub fn input_pre_update(
	clock: Res<ResourceInputClock>,
	mut action_state: ResMut<ResourceActionState>,
	mut tracking_state: ResMut<ResourceInputTrackingState>,
) {
	tracking_state.current_now_ms = clock.now_ms;
	tracking_state.current_tick_start_ms = clock.tick_start_ms;
	action_state_pre_update(&mut action_state);
	tracking_state.taps_this_tick.clear();
	tracking_state.double_taps_this_tick.clear();
	tracking_state.hold_starts_this_tick.clear();
	tracking_state.hold_stops_this_tick.clear();
	tracking_state.consumed_inputs.clear();
	tracking_state.latest_physical_states.clear();
	tracking_state.presses_this_frame.clear();
}
