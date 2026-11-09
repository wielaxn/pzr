//! Sampling a clip at a time (spec animation-clips AC9): linear position and scale, spherical rotation.

mod channels;
mod clip_binding;
mod key_span;
mod sample_clip;

pub use channels::{rotation_from_file_key, sample_rotation, sample_vector};
pub use clip_binding::ClipBinding;
pub use sample_clip::sample_clip;
