//! The object under the pointer (spec: sim/world-interaction.md WI30 to WI33): which objects of the map a screen point lies on, and which of them wins.
//!
//! The stock's picker is fed by the draw list of the last frame; this one finds the objects the same way from the map and the sprite packs: an object is
//! under the point when the point lies on a pixel its picture draws.

pub mod candidates;
pub mod picture_masks;
pub mod pointer;
pub mod scores;

pub use candidates::{Candidate, candidates_at};
pub use picture_masks::PictureMasks;
