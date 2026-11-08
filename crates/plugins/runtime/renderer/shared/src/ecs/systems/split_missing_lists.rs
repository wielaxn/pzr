//! Plan: takes the raw plain lists of the chunk levels that are not kept out of what the picture wants.

use pz_entities::{In, Out};

use crate::ecs::handoffs::{MissingChunks, MissingRaws, WantedLists};
use crate::frame::split_missing_lists as split;

/// The raw lists go on to be finished; the grids and the shape of each missing chunk wait until they are.
pub fn split_missing_lists(
	wanted: In<WantedLists>,
	chunks: Out<MissingChunks>,
	raws: Out<MissingRaws>,
) {
	if !wanted.is_made() {
		return;
	}
	let (shapes, missing) = split(wanted.take());
	chunks.put(shapes);
	raws.put(missing);
}
