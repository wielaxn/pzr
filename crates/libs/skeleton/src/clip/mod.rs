//! Animation clips: the keys of every animated bone. Plain data that the file readers fill and the sampler reads.

mod animation_clip;
mod bone_track;
mod clip_library;
mod keys;

pub use animation_clip::Clip;
pub use bone_track::BoneTrack;
pub use clip_library::ClipLibrary;
pub use keys::{Keyed, RotationKey, VectorKey};
