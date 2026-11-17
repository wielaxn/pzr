//! The components of a player's movement, one to a file.

pub mod adjusted_variables;
pub mod aiming;
pub mod body_turn;
pub mod clip_speed;
pub mod clip_travel_angle;
pub mod ground_underfoot;
pub mod height;
pub mod locomotion;
pub mod path_follow;
pub mod separation;
pub mod strafe_variables;

pub use adjusted_variables::AdjustedVariables;
pub use aiming::Aiming;
pub use body_turn::BodyTurn;
pub use clip_speed::{ClipSpeed, ClipTurn};
pub use clip_travel_angle::ClipTravelAngle;
pub use ground_underfoot::GroundUnderfoot;
pub use height::Height;
pub use locomotion::Locomotion;
pub use path_follow::{FollowStage, PathFollow, Steer};
pub use separation::Separation;
pub use strafe_variables::StrafeVariables;
