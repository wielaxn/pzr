//! Plan: the cut-away walls of the picture, without the chunks the window does not reach.

use std::sync::Arc;

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{ChosenCuts, Cutaway, SquareFacts};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::{CutawayPlan, keep_cuts_in_reach as in_reach};

/// Leaves out the cuts of chunks whose picture does not reach the window (C4b) and gathers the cut-away plan.
pub fn keep_cuts_in_reach(
	chosen: In<ChosenCuts>,
	facts: In<SquareFacts>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut times: ResMut<PhaseTimes>,
	mut plan: Out<Cutaway>,
) {
	let chosen = chosen.value();
	plan.0 = Some(Arc::new(CutawayPlan {
		level: request.current().shot.settings.z,
		roof_overhangs_by_tile_type: context.rules.roof_overhangs_fade_by_tile_type,
		flags: in_reach(&chosen.flags, &request.current().camera),
		squares: facts.value().clone(),
		collapsed: chosen.collapsed.clone(),
	}));
	times.0.lap("cutaway plan");
}
