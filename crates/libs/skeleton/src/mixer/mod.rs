//! The pose mixer (spec animation-clips AC11, AC12): which tracks count, in which order, and how their poses are mixed bone by bone
//! with a budget of weight 1 that the highest layer spends first.

mod limits;
mod mix_pose;
mod mix_track;
mod select_tracks;
mod weight_budget;

pub use limits::{LAYER_COUNT, MAX_MIXED_TRACKS, MIN_BONE_CONTRIBUTION, MIN_TRACK_WEIGHT};
pub(crate) use mix_pose::mix_bone;
pub use mix_pose::mix_pose;
pub use mix_track::MixTrack;
pub use select_tracks::{normalise_first_layer, select_tracks};
pub use weight_budget::share_budget;
