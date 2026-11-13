//! Last stage: shows a plain dark picture while the world loads and there is no picture to show yet.

use pz_entities::{Res, ResMut};

use crate::display::{Display, Presented};
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::frame_laps::FrameLaps;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::presentation::Presentation;

pub fn present_loading(
	setup: Res<Late<ClientSetup>>,
	mut display: ResMut<Late<Display>>,
	mut presentation: ResMut<Presentation>,
	mut laps: ResMut<FrameLaps>,
) {
	if presentation.present_by_loop
		|| presentation.composed.is_some()
		|| !presentation.needs_showing
		|| setup.get().options.counts_frames()
	{
		return;
	}
	match display.get_mut().present_loading() {
		Ok(Presented::Shown(_)) => presentation.needs_showing = false,
		Ok(Presented::Skipped) => {}
		Err(message) => presentation.failure = Some(message),
	}
	laps.0.lap("present loading");
}
