//! The spine twist (spec animation-clips AC19b): after the tracks are mixed, the five twist bones turn toward the twist angle so that the
//! upper body follows where the character aims or walks while the legs keep the clip's pose (the legs by [`crate::reparent`]).

mod full_turn;
mod heading;
mod turn_bone;
mod twist_bones;
mod twist_pass;
mod twist_step;

pub use full_turn::{full_turn, wrap_angle};
pub use heading::heading;
pub use turn_bone::turn_bone_about_vertical;
pub use twist_bones::TwistBones;
pub use twist_pass::{TwistRequest, twist_upper_body};
pub use twist_step::twist_step;
