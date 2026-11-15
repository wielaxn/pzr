//! The pose an actor is drawn in, for an actor whose drawn pose is made apart from the simulated one (Q339).

use pz_skeleton::Pose;

/// The local transform of every bone the actor is drawn with after the last update, and what the drawn mix remembers between updates. Only an
/// actor the host gave this component has a drawn pose; its `AnimationPose` stays the simulated one, so nothing but the picture changes. `None`
/// until the first mix, or when the clip store has no skeleton.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrawnPose {
	pub pose: Option<Pose>,
	/// The aim is held and its pose has been at full weight since the aim began: the arms are in the aim pose, and a key tap that hands the
	/// nodes over must not draw them away from it (Q339).
	pub aim_settled: bool,
}
