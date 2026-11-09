//! The pose an actor's animator made.

use pz_skeleton::Pose;

/// The local transform of every bone after the last update's mix; the renderer turns it into skin matrices. `None` until the first mix,
/// or when the clip store has no skeleton.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationPose(pub Option<Pose>);
