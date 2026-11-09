//! The numbers of the pose mixer (spec animation-clips AC11, AC12).

/// A track whose weight is below this is left out of the list (AC11).
pub const MIN_TRACK_WEIGHT: f32 = 0.001;

/// A contribution of this size or less is skipped for a bone (AC12).
pub const MIN_BONE_CONTRIBUTION: f32 = 0.001;

/// At most this many tracks are mixed; the layers run from 0 to 15 (AC11).
pub const MAX_MIXED_TRACKS: usize = 32;

/// The layers that exist: 0 is the root layer.
pub const LAYER_COUNT: u8 = 16;
