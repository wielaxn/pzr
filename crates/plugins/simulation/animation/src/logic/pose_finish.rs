//! How an actor's pose is finished after the mix (animation-clips AC19a, AC19b, AC20b).

use pz_skeleton::TwistRequest;

use crate::ecs::components::torso_twist::TorsoTwist;
use crate::ecs::components::twist_switch::TwistSwitch;
use crate::types::PoseFinish;

/// A person (an actor with the twist components) has its bones re-parented and, with the switch on, its spine twisted to the shoulder twist;
/// any other actor keeps the plain mix.
pub fn pose_finish(
	angles: Option<&TorsoTwist>,
	switch: Option<&TwistSwitch>,
) -> PoseFinish {
	let (Some(angles), Some(switch)) = (angles, switch) else {
		return PoseFinish::Plain;
	};
	PoseFinish::Person {
		twist: switch.on.then_some(TwistRequest {
			twist_angle: angles.shoulder,
			weight: switch.weight,
			aiming: switch.aiming,
		}),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn an_actor_without_the_twist_components_is_not_finished() {
		assert_eq!(pose_finish(None, None), PoseFinish::Plain);
		assert_eq!(pose_finish(Some(&TorsoTwist::default()), None), PoseFinish::Plain);
	}

	#[test]
	fn a_person_with_the_switch_off_is_only_re_parented() {
		let finish = pose_finish(Some(&TorsoTwist::default()), Some(&TwistSwitch::OFF));
		assert_eq!(
			finish,
			PoseFinish::Person {
				twist: None
			}
		);
	}

	#[test]
	fn a_person_with_the_switch_on_twists_to_the_shoulder_twist() {
		let angles = TorsoTwist {
			target: 0.5,
			twist: 0.4,
			shoulder: 0.3,
		};
		let switch = TwistSwitch {
			on: true,
			weight: 1.0,
			aiming: true,
		};
		let PoseFinish::Person {
			twist: Some(request),
		} = pose_finish(Some(&angles), Some(&switch))
		else {
			panic!("a twist was asked for");
		};
		assert_eq!((request.twist_angle, request.weight, request.aiming), (0.3, 1.0, true));
	}
}
