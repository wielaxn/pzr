//! Animation stage: the events of the nodes are kept for the timed actions of the characters (spec timed-actions TA13).

use pz_actors::{ActionEvent, ActionEvents};
use pz_entities::{In, ResMut};

use crate::ecs::handoffs::FiredEvents;

/// Replaces the list of the action events with the events this update's nodes fired, in the order they fired. The host's Lua step reads it after the
/// Animation stage; an update that fired nothing leaves it empty.
pub fn collect_action_events(
	fired: In<FiredEvents>,
	mut kept: ResMut<ActionEvents>,
) {
	kept.0.clear();
	kept.0.extend(fired.0.iter().map(|event| ActionEvent {
		character: event.actor,
		name: event.name.clone(),
		parameter: event.parameter.clone(),
	}));
}
