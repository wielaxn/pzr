//! How the mixed pose of an actor is finished.

use pz_skeleton::TwistRequest;

/// What happens to the pose after the tracks are mixed (animation-clips AC19b, AC20b).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PoseFinish {
	/// The mix is the pose: zombies and animals.
	Plain,
	/// A person: the spine twist when `twist` asks for it, then the thighs, clavicles and held items are re-parented.
	Person {
		twist: Option<TwistRequest>,
	},
}
