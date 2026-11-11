//! Animation stage: whether a person's spine twist is applied to the pose this update (animation-clips AC19a).

use pz_entities::Query;
use pz_player::{Aiming, Locomotion};

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::torso_twist::TorsoTwist;
use crate::ecs::components::twist_switch::TwistSwitch;
use crate::logic::twist_switch::{TwistFacts, twist_switch};

pub fn set_twist_switch(
	mut people: Query<(&Aiming, &Locomotion, &ActionMachine, &TorsoTwist, &mut TwistSwitch)>
) {
	for (aiming, locomotion, machine, twist, switch) in people.iter() {
		*switch = twist_switch(&TwistFacts {
			aiming: aiming.0,
			sneaking: locomotion.sneaking,
			state: &machine.0.current,
			children: &machine.0.children,
			target_twist: twist.target,
		});
	}
}
