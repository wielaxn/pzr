//! Animation stage: the events of the window states' nodes are kept for the window step (spec world-interaction WI12).

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::FiredEvents;
use crate::ecs::resources::window_events::WindowEvents;
use crate::logic::window_states::{
	ANIM_LOOPED_EVENT, CLOSE_SUCCESS_EVENT, OPEN_ATTEMPT_EVENT, OPEN_SUCCESS_EVENT,
};

const WINDOW_EVENTS: [&str; 4] =
	[ANIM_LOOPED_EVENT, OPEN_ATTEMPT_EVENT, OPEN_SUCCESS_EVENT, CLOSE_SUCCESS_EVENT];

/// Keeps the window events of this update, in the order the nodes fired them. The nodes' other events go to the plugins that read `FiredEvents`.
pub fn collect_window_events(
	fired: In<FiredEvents>,
	mut kept: ResMut<WindowEvents>,
) {
	kept.0.extend(
		fired.0.iter().filter(|event| WINDOW_EVENTS.contains(&event.name.as_str())).cloned(),
	);
}
