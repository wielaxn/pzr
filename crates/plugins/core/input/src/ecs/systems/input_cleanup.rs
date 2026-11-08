//! Input stage, first: the latched flags of the previous frame are cleared.

use pz_entities::ResMut;

use crate::ecs::resources::action_state::ResourceActionState;
use crate::logic::action_state::action_state_reset_latched;

pub fn input_cleanup(mut action_state: ResMut<ResourceActionState>) {
	action_state_reset_latched(&mut action_state);
}
