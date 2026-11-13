//! Root motion (spec animation-clips AC15, AC16, AC17): the clip's movement bone is not drawn moving; its displacement moves the character.

mod absolute_twist;
mod deferred_axis;
mod movement;
mod scales;
mod track_motion;

pub use absolute_twist::absolute_twist;
pub use deferred_axis::DeferredAxis;
pub use movement::{TrackMovement, clip_speed, root_motion_step};
pub use scales::MotionScales;
pub use track_motion::{clip_travel, track_displacement, track_rotation, without_turn_since};

/// The bone that carries the movement when a node names none (spec AC15).
pub const DEFAULT_ROOT_MOTION_BONE: &str = "Translation_Data";
