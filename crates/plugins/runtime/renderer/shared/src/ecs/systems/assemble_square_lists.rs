//! Plan: the squares in drawing order, the kept lists and the made ones together.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{FinishedSquares, SquareEntries, SquareLists};
use crate::ecs::resources::request::RenderRequest;
use crate::frame::assemble_square_lists as assemble;

/// Puts the made lists in the places of the `Made` entries, and counts the scene's tile objects on their squares.
pub fn assemble_square_lists(
	entries: In<SquareEntries>,
	finished: In<FinishedSquares>,
	request: Res<RenderRequest>,
	mut squares: Out<SquareLists>,
) {
	squares.0 = assemble(entries.take(), finished.take(), &request.current().shot);
}
