//! Plan: which walls the rules cut for the player.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{ChosenCuts, Setup, SquareFacts};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::selection_for;

/// The cut flags and the collapsed buildings the cut-away rules choose (spec `spec/render/cutaway.md` C1 to C7); none for a view with no
/// character when the rules say a free camera shows whole buildings.
pub fn select_cuts(
	facts: In<SquareFacts>,
	setup: In<Setup>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut chosen: Out<ChosenCuts>,
) {
	chosen.0 = Some(selection_for(
		&request.current().shot,
		&context.rules,
		facts.value(),
		&setup.value().player,
	));
}
