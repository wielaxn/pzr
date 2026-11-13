//! Last stage: shows the picture texture on the window, and reads back what the window got when a capture is wanted.

use pz_entities::{Res, ResMut};

use crate::display::{Display, Presented};
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::frame_laps::FrameLaps;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::presentation::Presentation;
use crate::logic::summary::{RunSummary, SKIPPED_FRAME_REST, handle_capture};

pub fn present_picture(
	setup: Res<Late<ClientSetup>>,
	mut display: ResMut<Late<Display>>,
	mut presentation: ResMut<Presentation>,
	mut summary: ResMut<RunSummary>,
	mut laps: ResMut<FrameLaps>,
) {
	let options = &setup.get().options;
	presentation.presented = false;
	presentation.present_times = None;
	if presentation.present_by_loop {
		return;
	}
	let showable = presentation.composed.is_some() || !options.shows_every_pass();
	if !(showable
		&& (presentation.needs_showing || presentation.exit_now || options.shows_every_pass()))
	{
		return;
	}
	let capture = presentation.exit_now && options.capture_or_report();
	match display.get_mut().present(capture) {
		Ok(Presented::Shown(captured)) => {
			summary.frames_presented += 1;
			presentation.presented = true;
			presentation.needs_showing = false;
			if let Some(captured) = captured
				&& let Err(message) = handle_capture(options, &captured, &mut summary)
			{
				presentation.failure = Some(message);
			}
		}
		Ok(Presented::Skipped) => std::thread::sleep(SKIPPED_FRAME_REST),
		Err(message) => presentation.failure = Some(message),
	}
	presentation.present_times = display.get().last_present();
	laps.0.lap("present");
}
