//! Last stage: what the frame's window events and the loop's control tell the presentation.

use pz_entities::{Res, ResMut};
use pz_platform::{LoopControl, WindowEvent, WindowEvents};

use crate::ecs::resources::presentation::Presentation;

/// An uncovered window must be given a picture again; a quit request, once made, stands; a failure of the window is passed on.
pub fn read_window_outcome(
	events: Res<WindowEvents>,
	control: Res<LoopControl>,
	mut presentation: ResMut<Presentation>,
) {
	let exposed = events.events.iter().any(|event| matches!(event, WindowEvent::Exposed { .. }));
	presentation.needs_showing |= exposed;
	presentation.quit_requested |= control.stop_requested;
	if presentation.failure.is_none() {
		presentation.failure = control.failure.clone();
	}
}
