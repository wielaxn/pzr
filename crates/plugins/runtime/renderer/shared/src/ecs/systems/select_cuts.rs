//! Plan: which walls the rules cut for the player.

use pz_entities::{In, Out};

use crate::ecs::handoffs::{ChosenCuts, Setup, SquareFacts};
use crate::world::cutaway::select_cuts as choose_cuts;

/// The cut flags and the collapsed buildings the cut-away rules choose (spec `spec/render/cutaway.md` C1 to C7).
pub fn select_cuts(
	facts: In<SquareFacts>,
	setup: In<Setup>,
	mut chosen: Out<ChosenCuts>,
) {
	chosen.0 = Some(choose_cuts(facts.value(), &setup.value().player));
}
