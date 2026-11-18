//! Last stage: puts the window's part of the exact canvas on the picture texture, unless that is what is shown already.

use std::time::{Duration, Instant};

use pz_entities::{Res, ResMut};
use pz_render_shared::ecs::resources::gpu::ShowRequest;
use pz_render_shared::stopwatch::Lap;

use crate::display::Display;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::composer::Composer;
use crate::ecs::resources::frame_laps::FrameLaps;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::presentation::Presentation;
use crate::logic::summary::RunSummary;
use crate::logic::timing::TimingLog;
use crate::renderer_choice::last_gpu_nanoseconds;
use crate::scene_state::{PictureToShow, SceneState, picture_to_show};

// The scheduler takes a system's inputs as parameters (up to eight), so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn compose_picture(
	setup: Res<Late<ClientSetup>>,
	mut display: ResMut<Late<Display>>,
	state: Res<SceneState>,
	mut composer: ResMut<Late<Composer>>,
	timing: Res<Late<TimingLog>>,
	mut presentation: ResMut<Presentation>,
	mut laps: ResMut<FrameLaps>,
	mut summary: ResMut<RunSummary>,
) {
	presentation.drew = false;
	let marker = presentation.marker.clone();
	let started = Instant::now();
	let Some(picture) = picture_to_show(
		&state,
		&setup.get().rules,
		display.get_mut(),
		&mut presentation.composed,
		&marker,
	) else {
		return;
	};
	let PictureToShow {
		show,
		camera,
		source,
		picture_age_passes,
		canvas_age_passes,
		request,
		canvas,
	} = picture;
	let composer = composer.get_mut();
	composer
		.runner
		.resources
		.read::<ShowRequest>()
		.expect("the compose plugin inserts the request")
		.put(show);
	composer.runner.tick();
	presentation.drew = true;
	presentation.picture_camera = Some(camera);
	presentation.picture_source = Some(source);
	presentation.picture_age_passes = Some(picture_age_passes);
	presentation.canvas_age_passes = Some(canvas_age_passes);
	presentation.picture_request = Some(request);
	presentation.canvas_number = Some(canvas);
	presentation.needs_showing = true;
	summary.draw_seconds += started.elapsed().as_secs_f64();
	summary.frames_drawn += 1;
	summary.pictures_composed += 1;
	laps.0.lap("compose");
	if timing.0.is_some() {
		composer.context.wait_until_idle();
		laps.0.lap("gpu finish");
		if let Some(nanoseconds) = last_gpu_nanoseconds(&composer.runner, &composer.context) {
			laps.0.absorb_lap(Lap {
				name: "gpu final pass",
				duration: Duration::from_nanos(nanoseconds),
			});
		}
	}
}
