//! The swing of a door or gate when it is toggled: which sprites swing, the clip's clock and the doors a toggle sets swinging (spec
//! `spec/render/object-animations.md` OA1 to OA4).

mod started_by;
mod swing;
mod swing_clips;

pub use started_by::{SwingStart, swing_starts};
pub use swing::{CLIP_SPEED, CLOSE_CLIP, OPEN_CLIP, ObjectSwing, SECONDS_PER_RAW_MULTIPLIER};
pub use swing_clips::SwingClips;
