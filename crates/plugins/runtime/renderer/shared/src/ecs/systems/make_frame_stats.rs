//! Canvas: what building the frame found.

use std::mem;

use pz_entities::{In, Out, ResMut};

use crate::ecs::handoffs::{Cutaway, DrawnFrame, PictureFacts, PlacedSprites, Stats};
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::frame::FrameStats;
use crate::stopwatch::Stopwatch;

/// The counts, the missing sprites, the cut-away plan and the phase times of the picture, for the run's manifest.
pub fn make_frame_stats(
	facts: In<PictureFacts>,
	placed: In<PlacedSprites>,
	cutaway: In<Cutaway>,
	drawn: In<DrawnFrame>,
	mut times: ResMut<PhaseTimes>,
	mut stats: Out<Stats>,
) {
	if !drawn.is_made() {
		return;
	}
	let (sprites_drawn, atlas_size) =
		drawn.with(|frame| (frame.draws.len(), (frame.atlas.width, frame.atlas.height)));
	stats.0 = Some(FrameStats {
		squares: facts.squares,
		sprites_drawn,
		missing_sprites: placed.missing.clone(),
		objects_drawn: facts.objects_drawn,
		atlas_size,
		cutaway: cutaway.value().clone(),
		phases: mem::replace(&mut times.0, Stopwatch::start()).into_laps(),
	});
}
